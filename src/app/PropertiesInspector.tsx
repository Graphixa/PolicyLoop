import { useMemo, useState } from 'react';
import { metadataFields, protectedKeys } from '../metadata';
import { useApi } from './api';
import { reviewLine } from './labels';
import { Banner, message } from './ui';
import type { DocState, DocumentSummary, MetadataDiagnostic } from './types';

const coreKeys = new Set(['id', 'title', 'collection', 'owner', 'review_date']);

function readStructured(source: string): { supported: true; fields: [string, string][] } | { supported: false } {
  try {
    return { supported: true, fields: metadataFields(source) };
  } catch {
    return { supported: false };
  }
}

export function PropertiesInspector({
  path,
  source,
  fields,
  summary,
  today,
  state,
  readOnly,
  dirty,
  collectionName,
  onChangeField,
  onSaveFirst,
}: {
  path: string;
  source: string;
  fields: Record<string, string>;
  summary: DocumentSummary | undefined;
  today: string;
  state: DocState;
  readOnly: boolean;
  dirty: boolean;
  collectionName: (id: string | null) => string;
  onChangeField: (field: string, value: string) => void;
  onSaveFirst: () => Promise<number[] | null>;
}) {
  const api = useApi();
  const parsed = useMemo(() => readStructured(source), [source]);
  const [newKey, setNewKey] = useState('');
  const [newVal, setNewVal] = useState('');
  const [propError, setPropError] = useState('');
  const [diags, setDiags] = useState<MetadataDiagnostic[] | null>(null);
  const [checking, setChecking] = useState(false);

  const extraFields = parsed.supported ? parsed.fields.filter(([k]) => !coreKeys.has(k)) : [];

  function addProperty() {
    const key = newKey.trim();
    if (!key) return;
    if (protectedKeys.has(key)) {
      setPropError(`“${key}” is protected and cannot be edited here.`);
      return;
    }
    if (!/^[A-Za-z0-9_]{1,80}$/.test(key)) {
      setPropError('Property names may only contain letters, numbers and underscores.');
      return;
    }
    if (parsed.supported && parsed.fields.some(([k]) => k === key)) {
      setPropError(`Property “${key}” already exists above.`);
      return;
    }
    setPropError('');
    onChangeField(key, newVal);
    setNewKey('');
    setNewVal('');
  }

  async function runDiagnostics() {
    setChecking(true);
    setPropError('');
    try {
      if (!readOnly && dirty) {
        const saved = await onSaveFirst();
        if (!saved) {
          setChecking(false);
          return;
        }
      }
      setDiags(await api.metadataDiagnostics(path));
    } catch (e) {
      setPropError(message(e));
    } finally {
      setChecking(false);
    }
  }

  function downloadCopy() {
    const base = path.split('/').pop()?.replace(/\.md$/i, '') || 'policy-draft';
    const url = URL.createObjectURL(new Blob([source], { type: 'text/markdown;charset=utf-8' }));
    const a = document.createElement('a');
    a.href = url;
    a.download = `${base}.md`;
    a.click();
    window.setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  return (
    <div>
      {summary?.duplicate_id && (
        <Banner tone="warn">Duplicate document ID: another file in this library uses “{fields.id ?? summary.id}”. Change one ID before approving.</Banner>
      )}
      <dl className="pl-props">
        <dt>Document ID</dt>
        <dd>{fields.id ?? '—'}</dd>
        <dt>Collection</dt>
        <dd>{collectionName(fields.collection ?? null)}</dd>
        <dt>
          <label htmlFor={`owner-${path}`}>Owner</label>
        </dt>
        <dd>
          <input
            key={`owner-${fields.owner ?? ''}`}
            id={`owner-${path}`}
            defaultValue={fields.owner ?? ''}
            readOnly={readOnly}
            onBlur={(e) => e.target.value.trim() !== (fields.owner ?? '') && e.target.value.trim() && onChangeField('owner', e.target.value.trim())}
          />
        </dd>
        <dt>
          <label htmlFor={`review-${path}`}>Review date</label>
        </dt>
        <dd>
          <input
            key={`review-${fields.review_date ?? ''}`}
            id={`review-${path}`}
            type="date"
            defaultValue={fields.review_date ?? ''}
            readOnly={readOnly}
            disabled={readOnly}
            onBlur={(e) => e.target.value && e.target.value !== fields.review_date && onChangeField('review_date', e.target.value)}
          />
          <small>{summary ? reviewLine(summary.review_status, summary.review_date, today) : ''}</small>
        </dd>
        {readOnly && (
          <dd className="pl-muted">
            Properties are locked with the text. {state === 'published' ? 'Create a new draft to change them.' : 'Return to draft to change them.'}
          </dd>
        )}
      </dl>

      <section className="pl-prop-section" aria-labelledby={`extra-props-${path}`}>
        <h3 id={`extra-props-${path}`}>Additional properties</h3>
        {!parsed.supported ? (
          <p className="pl-muted">Structured property editing is unavailable for this frontmatter. Use Source view to preserve unsupported YAML.</p>
        ) : (
          <>
            {extraFields.length === 0 ? (
              <p className="pl-muted">No extra properties recorded.</p>
            ) : (
              <dl className="pl-props" style={{ marginBottom: 'var(--space-2)' }}>
                {extraFields.map(([key, val]) => {
                  const locked = readOnly || protectedKeys.has(key);
                  return (
                    <div key={key}>
                      <dt>
                        <label htmlFor={`prop-${key}-${path}`}>{key}</label>
                      </dt>
                      <dd>
                        <input
                          key={`${key}-${val}`}
                          id={`prop-${key}-${path}`}
                          defaultValue={val}
                          readOnly={locked}
                          onBlur={(e) => e.target.value !== val && !locked && onChangeField(key, e.target.value)}
                          onKeyDown={(e) => e.key === 'Enter' && (e.target as HTMLInputElement).blur()}
                        />
                        {protectedKeys.has(key) && <small>Protected property</small>}
                      </dd>
                    </div>
                  );
                })}
              </dl>
            )}

            {!readOnly && (
              <form
                style={{ marginTop: 'var(--space-3)' }}
                onSubmit={(e) => {
                  e.preventDefault();
                  addProperty();
                }}
              >
                <label className="pl-field" style={{ marginBottom: 'var(--space-2)' }}>
                  <span>New property name</span>
                  <input value={newKey} onChange={(e) => setNewKey(e.target.value)} placeholder="e.g. clinical_lead" maxLength={80} />
                </label>
                <label className="pl-field" style={{ marginBottom: 'var(--space-2)' }}>
                  <span>Property value</span>
                  <input value={newVal} onChange={(e) => setNewVal(e.target.value)} placeholder="Value" maxLength={4096} />
                </label>
                <button type="submit" className="pl-btn pl-btn-small" disabled={!newKey.trim()}>
                  Add property
                </button>
              </form>
            )}
          </>
        )}
        {propError && <div style={{ marginTop: 8 }}><Banner tone="danger">{propError}</Banner></div>}
      </section>

      <section className="pl-prop-section" aria-labelledby={`diag-h-${path}`}>
        <h3 id={`diag-h-${path}`}>Property checks and export</h3>
        <div className="pl-actions-row" style={{ marginTop: 0 }}>
          <button type="button" className="pl-btn pl-btn-small" disabled={checking} onClick={() => void runDiagnostics()}>
            {checking ? 'Checking…' : 'Check properties'}
          </button>
          <button type="button" className="pl-btn pl-btn-small" onClick={downloadCopy}>
            Download .md copy
          </button>
        </div>
        {diags && (
          <div style={{ marginTop: 'var(--space-2)' }} role="status">
            {diags.length === 0 ? (
              <p className="pl-muted">No property issues found.</p>
            ) : (
              <ul className="pl-diag-list">
                {diags.map((d) => (
                  <li key={`${d.field}:${d.code}`} className="pl-problem">
                    {d.field}: {d.message}
                  </li>
                ))}
              </ul>
            )}
          </div>
        )}
      </section>
    </div>
  );
}
