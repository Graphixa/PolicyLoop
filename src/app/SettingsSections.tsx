import { useCallback, useEffect, useState } from 'react';
import { parse, parseDocument, stringify } from 'yaml';
import { FolderField } from '../FolderField';
import { useApi } from './api';
import { MoveRecoveryTools } from './MoveRecoveryTools';
import {
  formatDate,
  interruptedLine,
  noResumeLine,
  noRollBackLine,
  recoveryStatusDescription,
  suggestId,
  todayIso,
  uniquePath,
} from './labels';
import { Banner, StateChip, message } from './ui';
import type {
  AttemptInspection,
  AutomationTrigger,
  BackupInspection,
  CollectionEntry,
  ConversionReview,
  DocumentSummary,
  DraftPreview,
  InterruptedPublication,
  PublishedReviewEntry,
  RecoveryReport,
  ThemeConfig,
} from './types';

function themeToYaml(currentYaml: string, fields: { brand: string; accent: string; bodySize: number; headingSize: number; extendsTheme: string }) {
  const doc = parseDocument(currentYaml.trim() ? currentYaml : 'schema_version: 1\ntokens: {}\n', { uniqueKeys: true });
  if (doc.errors.length) throw new Error('Invalid theme YAML');
  if (!doc.get('schema_version')) doc.set('schema_version', 1);
  if (fields.extendsTheme.trim()) doc.set('extends', fields.extendsTheme.trim());
  else doc.delete('extends');
  if (!doc.get('tokens')) doc.set('tokens', {});
  doc.setIn(['tokens', 'brand'], fields.brand.trim() || 'PolicyLoop');
  doc.setIn(['tokens', 'accent'], fields.accent);
  doc.setIn(['tokens', 'body_size'], fields.bodySize);
  doc.setIn(['tokens', 'heading_size'], fields.headingSize);
  return doc.toString();
}

export function BrandingSection({ summaries }: { summaries: DocumentSummary[] }) {
  const api = useApi();
  const [themes, setThemes] = useState<Record<string, ThemeConfig>>({});
  const [selected, setSelected] = useState('default');
  const [newId, setNewId] = useState('');
  const [brand, setBrand] = useState('PolicyLoop');
  const [accent, setAccent] = useState('#245b59');
  const [bodySize, setBodySize] = useState(11);
  const [headingSize, setHeadingSize] = useState(18);
  const [extendsTheme, setExtendsTheme] = useState('');
  const [yaml, setYaml] = useState("schema_version: 1\ntokens:\n  brand: PolicyLoop\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18\n");
  const [showYaml, setShowYaml] = useState(false);
  const [previewPath, setPreviewPath] = useState('');
  const [preview, setPreview] = useState<DraftPreview | null>(null);
  const [status, setStatus] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  const loadIntoForm = useCallback((id: string, map: Record<string, ThemeConfig>) => {
    const cfg = map[id];
    if (!cfg) return;
    setBrand(cfg.tokens.brand ?? '');
    setAccent(cfg.tokens.accent ?? '#245b59');
    setBodySize(cfg.tokens.body_size ?? 11);
    setHeadingSize(cfg.tokens.heading_size ?? 18);
    setExtendsTheme(cfg.extends ?? '');
    setYaml(stringify(cfg));
  }, []);

  const refresh = useCallback(async () => {
    try {
      const map = await api.listThemes();
      setThemes(map);
      const ids = Object.keys(map);
      if (ids.length > 0) {
        const target = map[selected] ? selected : map.default ? 'default' : ids[0];
        setSelected(target);
        loadIntoForm(target, map);
      }
      setError('');
    } catch (e) {
      setError(message(e));
    }
  }, [api, selected, loadIntoForm]);

  useEffect(() => {
    void refresh();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [api]);

  useEffect(() => {
    if (!previewPath && summaries.length > 0) setPreviewPath(summaries[0].path);
  }, [summaries, previewPath]);

  const themeIds = Object.keys(themes).sort();
  const exists = Boolean(themes[selected]);

  async function saveTheme() {
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const nextYaml = showYaml ? yaml : themeToYaml(yaml, { brand, accent, bodySize, headingSize, extendsTheme });
      setYaml(nextYaml);
      if (exists) {
        if (!window.confirm(`Update theme “${selected}”? This affects future publications and previews only.`)) return;
        const expected = await api.themeDigest(selected);
        await api.replaceTheme(selected, expected, nextYaml);
        setStatus(`Theme “${selected}” saved for future publications.`);
      } else {
        await api.createTheme(selected, nextYaml);
        setStatus(`Theme “${selected}” created for future publications.`);
      }
      const map = await api.listThemes();
      setThemes(map);
      loadIntoForm(selected, map);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function createNewTheme() {
    const id = newId.trim();
    if (!id) return;
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const nextYaml = themeToYaml('', { brand: brand || id, accent, bodySize, headingSize, extendsTheme });
      await api.createTheme(id, nextYaml);
      setNewId('');
      setSelected(id);
      const map = await api.listThemes();
      setThemes(map);
      loadIntoForm(id, map);
      setStatus(`Theme “${id}” created.`);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function runPreview() {
    if (!previewPath) return;
    setBusy(true);
    setError('');
    try {
      setPreview(await api.draftPreview(previewPath, selected));
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="pl-section" aria-labelledby="brand-h">
      <h2 id="brand-h">Branding</h2>
      <Banner tone="info">
        Changes here apply to future publications and draft previews only. Already published documents stay as they were published. Single-document publishing uses the <strong>default</strong> theme.
      </Banner>
      {error && <Banner tone="danger">{error}</Banner>}
      {status && <Banner tone="success">{status}</Banner>}

      <div className="pl-form-row">
        <label className="pl-field">
          <span>Active theme</span>
          <select
            value={exists ? selected : '__new__'}
            onChange={(e) => {
              const id = e.target.value;
              if (id === '__new__') return;
              setSelected(id);
              loadIntoForm(id, themes);
              setPreview(null);
              setStatus('');
            }}
          >
            {!exists && <option value="__new__">{selected} (not yet created)</option>}
            {themeIds.map((id) => (
              <option key={id} value={id}>
                {id}
              </option>
            ))}
          </select>
        </label>
        <div className="pl-field">
          <span>Create another theme</span>
          <div className="pl-actions-row" style={{ marginTop: 0 }}>
            <input aria-label="New theme ID" placeholder="e.g. clinical-pdf" value={newId} onChange={(e) => setNewId(e.target.value)} />
            <button type="button" className="pl-btn" disabled={busy || !newId.trim()} onClick={() => void createNewTheme()}>
              Create theme
            </button>
          </div>
        </div>
      </div>

      <div className="pl-card" style={{ marginBottom: 'var(--space-4)' }}>
        <div className="pl-form-row">
          <label className="pl-field">
            <span>Organisation or brand heading</span>
            <input value={brand} onChange={(e) => setBrand(e.target.value)} />
          </label>
          <label className="pl-field">
            <span>Accent colour</span>
            <input type="color" value={/^#[0-9a-fA-F]{6}$/.test(accent) ? accent : '#245b59'} onChange={(e) => setAccent(e.target.value)} />
          </label>
          <label className="pl-field">
            <span>Body text size (pt)</span>
            <input type="number" min={8} max={24} value={bodySize} onChange={(e) => setBodySize(Number(e.target.value))} />
          </label>
          <label className="pl-field">
            <span>Heading size (pt)</span>
            <input type="number" min={10} max={48} value={headingSize} onChange={(e) => setHeadingSize(Number(e.target.value))} />
          </label>
        </div>
        <label className="pl-field pl-narrow">
          <span>Inherits from theme (optional)</span>
          <input value={extendsTheme} onChange={(e) => setExtendsTheme(e.target.value)} placeholder="Leave blank for standalone theme" />
        </label>

        <div style={{ borderInlineStart: `4px solid ${accent}`, padding: '8px 12px', background: 'var(--canvas-nav)', marginBottom: 'var(--space-3)' }}>
          <strong style={{ color: accent, fontSize: `${headingSize}pt`, display: 'block' }}>{brand || 'PolicyLoop'}</strong>
          <p style={{ fontSize: `${bodySize}pt`, margin: '4px 0 0' }}>Sample policy body text for future publications.</p>
        </div>

        <label className="pl-check">
          <input
            type="checkbox"
            checked={showYaml}
            onChange={(e) => {
              if (e.target.checked) {
                try {
                  setYaml(themeToYaml(yaml, { brand, accent, bodySize, headingSize, extendsTheme }));
                } catch {
                  /* keep yaml as-is */
                }
              }
              setShowYaml(e.target.checked);
            }}
          />
          Edit raw theme YAML
        </label>
        {showYaml && (
          <label className="pl-field">
            <span>Theme YAML</span>
            <textarea rows={8} value={yaml} onChange={(e) => setYaml(e.target.value)} style={{ fontFamily: 'var(--font-mono)' }} />
          </label>
        )}

        <div className="pl-actions-row">
          <button type="button" className="pl-btn pl-btn-primary" disabled={busy} onClick={() => void saveTheme()}>
            {exists ? `Save theme “${selected}”` : `Create theme “${selected}”`}
          </button>
          <button type="button" className="pl-btn" disabled={busy} onClick={() => void refresh()}>
            Reload themes
          </button>
        </div>
      </div>

      {summaries.length > 0 && (
        <div className="pl-card">
          <h3>Preview a saved draft with “{selected}”</h3>
          <div className="pl-actions-row">
            <label className="pl-field" style={{ margin: 0, minWidth: 220 }}>
              <span className="pl-sr-only">Document to preview</span>
              <select value={previewPath} onChange={(e) => setPreviewPath(e.target.value)}>
                {summaries.map((s) => (
                  <option key={s.path} value={s.path}>
                    {s.title}
                  </option>
                ))}
              </select>
            </label>
            <button type="button" className="pl-btn" disabled={busy || !exists || !previewPath} onClick={() => void runPreview()}>
              Preview draft
            </button>
          </div>
          {preview && <iframe className="pl-preview" style={{ marginTop: 12 }} title="Draft theme preview" sandbox="" srcDoc={preview.html} />}
        </div>
      )}
    </section>
  );
}

export function TemplatesAndCollectionsSection({ collections, onChanged }: { collections: CollectionEntry[]; onChanged: () => void }) {
  const api = useApi();
  const [colName, setColName] = useState('');
  const [colId, setColId] = useState('');
  const [colMonths, setColMonths] = useState(12);
  const [colReq, setColReq] = useState('owner, review_date');
  const [defaults, setDefaults] = useState<Record<string, string | null>>({});

  const [templateIds, setTemplateIds] = useState<string[]>([]);
  const [templateId, setTemplateId] = useState('');
  const [templateName, setTemplateName] = useState('');
  const [templateBody, setTemplateBody] = useState('## Purpose\n\n## Scope\n\n## Policy statement\n');
  const [loadedHash, setLoadedHash] = useState<{ id: string; hash: number[] } | null>(null);
  const [status, setStatus] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  const refresh = useCallback(async () => {
    try {
      const [ids, pairs] = await Promise.all([
        api.listCustomTemplates(),
        Promise.all(collections.map(async (c) => [c.id, await api.customDefault(c.id).catch(() => null)] as const)),
      ]);
      setTemplateIds(ids);
      setDefaults(Object.fromEntries(pairs));
    } catch (e) {
      setError(message(e));
    }
  }, [api, collections]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function createCollection() {
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const id = (colId.trim() || colName.trim().toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '')) || 'collection';
      const required = colReq
        .split(',')
        .map((s) => s.trim())
        .filter(Boolean);
      await api.createCollection(id, colName.trim(), colMonths, required);
      setColName('');
      setColId('');
      setStatus(`Collection “${colName.trim()}” created.`);
      onChanged();
      await refresh();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function loadTemplate(id: string) {
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const [tpl, hash] = await api.customTemplateSnapshot(id);
      setTemplateId(id);
      setTemplateName(tpl.name);
      setTemplateBody(tpl.body);
      setLoadedHash({ id, hash });
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function saveTemplate() {
    const id = templateId.trim();
    if (!id || !templateName.trim() || !templateBody.trim()) return;
    setBusy(true);
    setError('');
    setStatus('');
    try {
      if (loadedHash && loadedHash.id === id) {
        if (!window.confirm(`Update template “${id}”? Existing documents are unchanged; future drafts using it will use the new body.`)) return;
        await api.replaceCustomTemplate(id, loadedHash.hash, { schema_version: 1, name: templateName.trim(), body: templateBody });
        const [, nextHash] = await api.customTemplateSnapshot(id);
        setLoadedHash({ id, hash: nextHash });
        setStatus(`Template “${id}” updated.`);
      } else {
        await api.createCustomTemplate(id, { schema_version: 1, name: templateName.trim(), body: templateBody });
        const [, nextHash] = await api.customTemplateSnapshot(id);
        setLoadedHash({ id, hash: nextHash });
        setStatus(`Template “${id}” created.`);
      }
      await refresh();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function changeDefault(collectionId: string, next: string | null) {
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const current = defaults[collectionId] ?? null;
      if (next) {
        await api.setCustomDefault(collectionId, current, next);
        setStatus(`Default template for “${collectionId}” set to “${next}”.`);
      } else if (current) {
        await api.clearCustomDefault(collectionId, current);
        setStatus(`Cleared custom default template for “${collectionId}” (reverted to built-in default).`);
      }
      await refresh();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="pl-section" aria-labelledby="tpl-h">
      <h2 id="tpl-h">Templates and collections</h2>
      <p className="pl-muted">Collections group policies and set review schedules. Changing a template affects future drafts only; existing documents keep their text.</p>
      {error && <Banner tone="danger">{error}</Banner>}
      {status && <Banner tone="success">{status}</Banner>}

      <div className="pl-card" style={{ marginBottom: 'var(--space-4)' }}>
        <h3>Collections ({collections.length})</h3>
        {collections.length > 0 && (
          <div className="pl-table-wrap" style={{ marginBottom: 'var(--space-4)' }}>
            <table className="pl-table">
              <thead>
                <tr>
                  <th scope="col">Collection</th>
                  <th scope="col">Review cycle</th>
                  <th scope="col">Required fields</th>
                  <th scope="col">Default template</th>
                </tr>
              </thead>
              <tbody>
                {collections.map((c) => {
                  const cur = defaults[c.id] ?? '';
                  return (
                    <tr key={c.id}>
                      <th scope="row">
                        {c.schema.name}
                        <span className="pl-id">{c.id}</span>
                      </th>
                      <td>{c.schema.review_interval_months} months</td>
                      <td>{c.schema.required_metadata.join(', ') || 'None'}</td>
                      <td>
                        <select
                          aria-label={`Default template for ${c.schema.name}`}
                          disabled={busy}
                          value={cur}
                          onChange={(e) => void changeDefault(c.id, e.target.value || null)}
                        >
                          <option value="">Built-in default</option>
                          {templateIds.map((tid) => (
                            <option key={tid} value={tid}>
                              {tid}
                            </option>
                          ))}
                        </select>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}

        <h4>New collection</h4>
        <div className="pl-form-row">
          <label className="pl-field">
            <span>Collection name</span>
            <input value={colName} onChange={(e) => setColName(e.target.value)} placeholder="Infection control" />
          </label>
          <label className="pl-field">
            <span>Identifier (optional)</span>
            <input value={colId} onChange={(e) => setColId(e.target.value)} placeholder="infection-control" />
          </label>
          <label className="pl-field">
            <span>Review interval (months)</span>
            <input type="number" min={1} max={120} value={colMonths} onChange={(e) => setColMonths(Number(e.target.value))} />
          </label>
          <label className="pl-field">
            <span>Required fields (comma separated)</span>
            <input value={colReq} onChange={(e) => setColReq(e.target.value)} />
          </label>
        </div>
        <button type="button" className="pl-btn pl-btn-primary" disabled={busy || !colName.trim()} onClick={() => void createCollection()}>
          Create collection
        </button>
      </div>

      <div className="pl-card">
        <h3>Custom templates ({templateIds.length})</h3>
        {templateIds.length > 0 && (
          <div className="pl-actions-row" style={{ marginBottom: 'var(--space-3)' }}>
            {templateIds.map((id) => (
              <button key={id} type="button" className="pl-btn pl-btn-small" disabled={busy} onClick={() => void loadTemplate(id)}>
                Edit {id}
              </button>
            ))}
          </div>
        )}
        <div className="pl-form-row">
          <label className="pl-field">
            <span>Template ID</span>
            <input
              value={templateId}
              onChange={(e) => {
                setTemplateId(e.target.value);
                if (loadedHash && loadedHash.id !== e.target.value) setLoadedHash(null);
              }}
              placeholder="clinical-procedure"
            />
          </label>
          <label className="pl-field">
            <span>Template name</span>
            <input value={templateName} onChange={(e) => setTemplateName(e.target.value)} placeholder="Clinical procedure" />
          </label>
        </div>
        <label className="pl-field">
          <span>Template Markdown body (must not include --- frontmatter)</span>
          <textarea rows={6} value={templateBody} onChange={(e) => setTemplateBody(e.target.value)} style={{ fontFamily: 'var(--font-mono)' }} />
        </label>
        <div className="pl-actions-row">
          <button
            type="button"
            className="pl-btn pl-btn-primary"
            disabled={busy || !templateId.trim() || !templateName.trim() || !templateBody.trim()}
            onClick={() => void saveTemplate()}
          >
            {loadedHash?.id === templateId.trim() ? 'Save template changes' : 'Create template'}
          </button>
          {loadedHash && (
            <button
              type="button"
              className="pl-btn"
              onClick={() => {
                setLoadedHash(null);
                setTemplateId('');
                setTemplateName('');
                setTemplateBody('## Purpose\n\n## Scope\n\n## Policy statement\n');
              }}
            >
              New blank template
            </button>
          )}
        </div>
      </div>
    </section>
  );
}

export function BackupSection({ onSwitch }: { onSwitch: () => void }) {
  const api = useApi();
  const [destination, setDestination] = useState('');
  const [inspection, setInspection] = useState<BackupInspection | null>(null);
  const [status, setStatus] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  async function runExport() {
    if (!destination.trim() || !window.confirm('Export a verified backup of the private workspace to this folder?')) return;
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const m = await api.backupWorkspace(destination.trim());
      setInspection('verified');
      setStatus(`Backup verified and exported (${m.entries.length} files).`);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function verify() {
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const [state, count] = await Promise.all([api.inspectBackup(destination.trim()), api.verifyBackup(destination.trim()).catch(() => null)]);
      setInspection(state);
      setStatus(count !== null ? `Backup verified (${count} files).` : `Backup status: ${state}.`);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function resume() {
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const m = await api.resumeBackupExport(destination.trim());
      setInspection('verified');
      setStatus(`Interrupted export resumed and verified (${m.entries.length} files).`);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function reconcile() {
    setBusy(true);
    setError('');
    setStatus('');
    try {
      await api.reconcileBackup(destination.trim());
      setInspection('verified');
      setStatus('Incomplete backup verified and finalised.');
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="pl-section" aria-labelledby="backup-h">
      <h2 id="backup-h">Backup</h2>
      <p className="pl-muted">Export a self-contained copy of your drafts, history, templates and approvals to a folder outside this workspace.</p>
      {error && <Banner tone="danger">{error}</Banner>}
      {status && <Banner tone="success">{status}</Banner>}
      <div className="pl-card">
        <FolderField label="Backup folder" value={destination} onChange={setDestination} disabled={busy} hint="Choose an empty folder outside your private and staff folders." />
        <div className="pl-actions-row">
          <button type="button" className="pl-btn pl-btn-primary" disabled={busy || !destination.trim()} onClick={() => void runExport()}>
            Export backup
          </button>
          <button type="button" className="pl-btn" disabled={busy || !destination.trim()} onClick={() => void verify()}>
            Verify backup
          </button>
          {inspection === 'incomplete' && (
            <>
              <button type="button" className="pl-btn" disabled={busy} onClick={() => void resume()}>
                Resume interrupted export
              </button>
              <button type="button" className="pl-btn" disabled={busy} onClick={() => void reconcile()}>
                Reconcile export
              </button>
            </>
          )}
        </div>
        <p className="pl-muted" style={{ marginTop: 'var(--space-4)' }}>
          To restore a workspace from a backup, switch to the Welcome screen first (the active workspace must be closed before restoring).{' '}
          <button type="button" className="pl-link" onClick={onSwitch}>
            Switch workspace
          </button>
        </p>
      </div>
    </section>
  );
}

export function ImportSection({
  collections,
  summaries,
  onImported,
}: {
  collections: CollectionEntry[];
  summaries: DocumentSummary[];
  onImported: (path: string) => void;
}) {
  const api = useApi();
  const [executable, setExecutable] = useState('');
  const [file, setFile] = useState<File | null>(null);
  const [review, setReview] = useState<ConversionReview | null>(null);
  const [docTitle, setDocTitle] = useState('');
  const [collection, setCollection] = useState(collections[0]?.id ?? '');
  const [docId, setDocId] = useState('');
  const [path, setPath] = useState('');
  const [owner, setOwner] = useState('');
  const [reviewDate, setReviewDate] = useState('');
  const [status, setStatus] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!collection && collections[0]) setCollection(collections[0].id);
  }, [collections, collection]);

  function seedFieldsFromFile(selectedFile: File | null) {
    setFile(selectedFile);
    setReview(null);
    setStatus('');
    setError('');
    if (!selectedFile) return;
    const baseTitle = selectedFile.name.replace(/\.docx$/i, '').replace(/[_-]+/g, ' ').trim() || 'Imported policy';
    setDocTitle(baseTitle);
    const col = collection || collections[0]?.id || 'clinical';
    setDocId(suggestId(col, summaries.map((s) => s.id)));
    setPath(uniquePath(baseTitle, summaries.map((s) => s.path)));
  }

  async function convert() {
    if (!file) return;
    setBusy(true);
    setError('');
    setStatus('');
    try {
      if (file.size > 32 * 1024 * 1024) throw new Error('DOCX exceeds 32 MiB');
      const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
      const res = await api.convertDocxReview(bytes, executable.trim());
      setReview(res);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function accept() {
    if (!review) return;
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const metadata: Record<string, string> = {
        id: docId.trim(),
        title: docTitle.trim(),
        collection: collection.trim(),
      };
      if (owner.trim()) metadata.owner = owner.trim();
      if (reviewDate.trim()) metadata.review_date = reviewDate.trim();
      await api.acceptDocxReview(path.trim(), review.digest, metadata);
      const createdPath = path.trim();
      setReview(null);
      setFile(null);
      setStatus(`Imported “${docTitle.trim()}” as a private draft.`);
      onImported(createdPath);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function discard() {
    setBusy(true);
    try {
      await api.discardDocxReview();
      setReview(null);
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="pl-section" aria-labelledby="import-h">
      <h2 id="import-h">Import Word document (.docx)</h2>
      <Banner tone="info">
        Conversion runs locally using a trusted Pandoc executable you specify. Formatting may need adjustment, and imported files always become a private draft—never approved or published automatically.
      </Banner>
      {error && <Banner tone="danger">{error}</Banner>}
      {status && <Banner tone="success">{status}</Banner>}

      <div className="pl-card">
        <label className="pl-field">
          <span>Trusted Pandoc executable (full path)</span>
          <input value={executable} onChange={(e) => setExecutable(e.target.value)} placeholder="C:\Program Files\Pandoc\pandoc.exe" disabled={busy} />
        </label>
        <div className="pl-actions-row">
          <label className="pl-btn pl-file-btn">
            <span>{file ? `Selected: ${file.name}` : 'Choose .docx file'}</span>
            <input type="file" accept=".docx" onChange={(e) => seedFieldsFromFile(e.target.files?.[0] ?? null)} />
          </label>
          <button type="button" className="pl-btn pl-btn-primary" disabled={busy || !file || !executable.trim()} onClick={() => void convert()}>
            {busy ? 'Converting…' : 'Convert for review'}
          </button>
        </div>

        {review && (
          <div style={{ marginTop: 'var(--space-4)' }}>
            {review.warnings.length > 0 && (
              <Banner tone="warn">
                <strong>Conversion warnings ({review.warnings.length}):</strong> {review.warnings.join(' ')}
              </Banner>
            )}
            <label className="pl-field">
              <span>Converted Markdown preview</span>
              <textarea readOnly rows={8} value={review.markdown} style={{ fontFamily: 'var(--font-mono)' }} />
            </label>
            {review.assets.length > 0 && <p className="pl-muted">Extracted media files: {review.assets.join(', ')}</p>}

            <div className="pl-form-row">
              <label className="pl-field">
                <span>Document title</span>
                <input value={docTitle} onChange={(e) => setDocTitle(e.target.value)} />
              </label>
              <label className="pl-field">
                <span>Document ID</span>
                <input value={docId} onChange={(e) => setDocId(e.target.value)} />
              </label>
              <label className="pl-field">
                <span>Collection</span>
                <select value={collection} onChange={(e) => setCollection(e.target.value)}>
                  {collections.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.schema.name}
                    </option>
                  ))}
                </select>
              </label>
              <label className="pl-field">
                <span>File name</span>
                <input value={path} onChange={(e) => setPath(e.target.value)} />
              </label>
              <label className="pl-field">
                <span>Owner (optional)</span>
                <input value={owner} onChange={(e) => setOwner(e.target.value)} />
              </label>
              <label className="pl-field">
                <span>Next review date (optional)</span>
                <input type="date" value={reviewDate} onChange={(e) => setReviewDate(e.target.value)} />
              </label>
            </div>
            <div className="pl-actions-row">
              <button
                type="button"
                className="pl-btn pl-btn-primary"
                disabled={busy || !docTitle.trim() || !docId.trim() || !collection.trim() || !path.trim()}
                onClick={() => void accept()}
              >
                Accept and open draft
              </button>
              <button type="button" className="pl-btn" disabled={busy} onClick={() => void discard()}>
                Discard
              </button>
            </div>
          </div>
        )}
      </div>
    </section>
  );
}

export function AutomationSection() {
  const api = useApi();
  const [newId, setNewId] = useState('review');
  const [newTrigger, setNewTrigger] = useState<AutomationTrigger>('manual');
  const [actions, setActions] = useState<Record<string, boolean>>({ validate: true, export_register: false, review_reminder: false });
  const [maxRetries, setMaxRetries] = useState(0);

  const [knownIds, setKnownIds] = useState<string[]>(['review']);
  const [runId, setRunId] = useState('review');
  const [runTrigger, setRunTrigger] = useState<AutomationTrigger>('manual');
  const [runKey, setRunKey] = useState('daily');
  const [plan, setPlan] = useState<string[] | null>(null);
  const [attempts, setAttempts] = useState<AttemptInspection[] | null>(null);
  const [reminders, setReminders] = useState<PublishedReviewEntry[] | null>(null);
  const [status, setStatus] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  async function create() {
    const selectedActions = Object.entries(actions)
      .filter(([, on]) => on)
      .map(([k]) => k);
    if (!newId.trim() || selectedActions.length === 0) return;
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const yaml = stringify({
        schema_version: 1,
        id: newId.trim(),
        trigger: newTrigger,
        actions: selectedActions,
        max_retries: maxRetries,
      });
      await api.createAutomation(yaml);
      setKnownIds((ids) => (ids.includes(newId.trim()) ? ids : [...ids, newId.trim()]));
      setRunId(newId.trim());
      setRunTrigger(newTrigger);
      setStatus(`Automation “${newId.trim()}” saved in automations/${newId.trim()}.yaml.`);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function dryRun() {
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const steps = await api.automationPlan(runId.trim(), runTrigger);
      setPlan(steps);
      setStatus(steps.length ? `Dry run planned ${steps.length} step(s).` : 'No actions match that trigger.');
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function runNow() {
    if (!runKey.trim() || !window.confirm(`Run local automation “${runId.trim()}”?`)) return;
    setBusy(true);
    setError('');
    setStatus('');
    try {
      const outcome = await api.automationRun(runId.trim(), runKey.trim(), runTrigger, todayIso());
      setStatus(`Automation run finished: ${outcome}.`);
      setAttempts(await api.inspectBuiltinAttempts(runId.trim(), runKey.trim(), todayIso()));
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function inspectAttempts() {
    setBusy(true);
    setError('');
    try {
      setAttempts(await api.inspectBuiltinAttempts(runId.trim(), runKey.trim(), todayIso()));
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function checkReminders() {
    setBusy(true);
    setError('');
    try {
      setReminders(await api.publishedReminders(todayIso()));
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="pl-section" aria-labelledby="auto-h">
      <h2 id="auto-h">Automation</h2>
      <p className="pl-muted">
        Built-in automations run only on this computer when you start them here. Saved definitions live under <code>automations/&lt;id&gt;.yaml</code> in your private folder (the app cannot list existing automation files automatically yet, so enter any existing ID below).
      </p>
      {error && <Banner tone="danger">{error}</Banner>}
      {status && <Banner tone="success">{status}</Banner>}

      <div className="pl-card" style={{ marginBottom: 'var(--space-4)' }}>
        <h3>Create automation</h3>
        <div className="pl-form-row">
          <label className="pl-field">
            <span>Automation ID</span>
            <input value={newId} onChange={(e) => setNewId(e.target.value)} />
          </label>
          <label className="pl-field">
            <span>Trigger</span>
            <select value={newTrigger} onChange={(e) => setNewTrigger(e.target.value as AutomationTrigger)}>
              <option value="manual">Manual</option>
              <option value="review_due">Review due</option>
            </select>
          </label>
          <label className="pl-field">
            <span>Maximum retries (0–3)</span>
            <input type="number" min={0} max={3} value={maxRetries} onChange={(e) => setMaxRetries(Number(e.target.value))} />
          </label>
        </div>
        <div style={{ display: 'flex', flexWrap: 'wrap', gap: 'var(--space-4)', marginBottom: 'var(--space-3)' }}>
          <label className="pl-check">
            <input type="checkbox" checked={actions.validate} onChange={(e) => setActions((a) => ({ ...a, validate: e.target.checked }))} />
            Validate documents
          </label>
          <label className="pl-check">
            <input type="checkbox" checked={actions.export_register} onChange={(e) => setActions((a) => ({ ...a, export_register: e.target.checked }))} />
            Export register
          </label>
          <label className="pl-check">
            <input type="checkbox" checked={actions.review_reminder} onChange={(e) => setActions((a) => ({ ...a, review_reminder: e.target.checked }))} />
            Review reminders
          </label>
        </div>
        <button
          type="button"
          className="pl-btn pl-btn-primary"
          disabled={busy || !newId.trim() || !Object.values(actions).some(Boolean)}
          onClick={() => void create()}
        >
          Save automation
        </button>
      </div>

      <div className="pl-card" style={{ marginBottom: 'var(--space-4)' }}>
        <h3>Run or check an automation</h3>
        {knownIds.length > 0 && (
          <div className="pl-actions-row" style={{ marginTop: 0, marginBottom: 'var(--space-3)' }}>
            <span className="pl-muted">Recent IDs:</span>
            {knownIds.map((id) => (
              <button key={id} type="button" className="pl-btn pl-btn-small" onClick={() => setRunId(id)}>
                {id}
              </button>
            ))}
          </div>
        )}
        <div className="pl-form-row">
          <label className="pl-field">
            <span>Automation ID</span>
            <input value={runId} onChange={(e) => setRunId(e.target.value)} />
          </label>
          <label className="pl-field">
            <span>Trigger</span>
            <select value={runTrigger} onChange={(e) => setRunTrigger(e.target.value as AutomationTrigger)}>
              <option value="manual">Manual</option>
              <option value="review_due">Review due</option>
            </select>
          </label>
          <label className="pl-field">
            <span>Run key</span>
            <input value={runKey} onChange={(e) => setRunKey(e.target.value)} placeholder="daily" />
          </label>
        </div>
        <div className="pl-actions-row">
          <button type="button" className="pl-btn" disabled={busy || !runId.trim()} onClick={() => void dryRun()}>
            Dry run
          </button>
          <button type="button" className="pl-btn pl-btn-primary" disabled={busy || !runId.trim() || !runKey.trim()} onClick={() => void runNow()}>
            Run automation
          </button>
          <button type="button" className="pl-btn" disabled={busy || !runId.trim() || !runKey.trim()} onClick={() => void inspectAttempts()}>
            Check today’s runs
          </button>
        </div>
        {plan && <p className="pl-muted" style={{ marginTop: 8 }}>Planned actions: {plan.length ? plan.join(', ') : 'None'}</p>}
        {attempts && (
          <p className="pl-muted" style={{ marginTop: 8 }}>
            Today’s attempts: {attempts.length ? attempts.map((a) => `#${a.attempt + 1} (${a.state})`).join(', ') : 'None recorded'}
          </p>
        )}
      </div>

      <div className="pl-card">
        <h3>Published review reminders</h3>
        <button type="button" className="pl-btn" disabled={busy} onClick={() => void checkReminders()}>
          Check published reminders for today
        </button>
        {reminders &&
          (reminders.length === 0 ? (
            <p className="pl-muted" style={{ marginTop: 8 }}>No published policies are overdue or due today.</p>
          ) : (
            <ul className="pl-list" style={{ marginTop: 12 }}>
              {reminders.map((r) => (
                <li key={`${r.document_id}:${r.revision}`} className="pl-row pl-row-static">
                  <div className="pl-row-main">
                    <strong>{r.title}</strong>
                    <span>
                      {r.document_id} · {r.review_date ? formatDate(r.review_date) : 'No date'} ({r.status})
                    </span>
                  </div>
                  <StateChip state="published" />
                </li>
              ))}
            </ul>
          ))}
      </div>
    </section>
  );
}

export function RecoveryTools({ onOpen, onChanged }: { onOpen?: (path: string) => void; onChanged?: () => void }) {
  const api = useApi();
  const [interruptedPubs, setInterruptedPubs] = useState<InterruptedPublication[]>([]);
  const [recoveryReports, setRecoveryReports] = useState<RecoveryReport[]>([]);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState('');
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      const [pubs, recs] = await Promise.all([api.interruptedPublications(), api.recovery()]);
      setInterruptedPubs(pubs);
      setRecoveryReports(recs);
    } catch (e) {
      setError(message(e));
    }
  }, [api]);

  useEffect(() => {
    void load();
  }, [load]);

  async function actPub(action: () => Promise<void>, doneText: string, confirmText?: string) {
    if (confirmText && !window.confirm(confirmText)) return;
    setBusy(true);
    setError('');
    setStatus('');
    try {
      await action();
      setStatus(doneText);
      await load();
      onChanged?.();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function restoreSave(report: RecoveryReport) {
    if (!report.replacement_hash) return;
    if (!window.confirm(`Put the earlier version of “${report.path}” back? Your newer save is kept in recovery files.`)) return;
    setBusy(true);
    setError('');
    setStatus('');
    try {
      await api.restoreRecovery(report.record, report.replacement_hash);
      setStatus(`Restored earlier version for ${report.path}.`);
      await load();
      onChanged?.();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div style={{ marginBottom: 'var(--space-5)' }}>
      {error && <Banner tone="danger">{error}</Banner>}
      {status && <Banner tone="success">{status}</Banner>}

      <div className="pl-card" style={{ marginBottom: 'var(--space-4)' }}>
        <h3>Interrupted publications</h3>
        {interruptedPubs.length === 0 ? (
          <p className="pl-muted">No interrupted publications found.</p>
        ) : (
          <ul className="pl-list">
            {interruptedPubs.map((item) => (
              <li key={item.transaction_id} className="pl-interrupted">
                <h4>Publication {item.transaction_id}</h4>
                {item.problem ? (
                  <p className="pl-muted">This record could not be read ({item.problem}). Nothing was changed.</p>
                ) : (
                  <>
                    <p>{interruptedLine[item.kind]}</p>
                    {!item.can_roll_back && <p className="pl-muted">{noRollBackLine}</p>}
                    {!item.can_resume && <p className="pl-muted">{noResumeLine}</p>}
                    <div className="pl-banner-actions">
                      <button
                        type="button"
                        className="pl-btn pl-btn-primary pl-btn-small"
                        disabled={busy || !item.can_resume}
                        onClick={() => void actPub(() => api.resumeInterrupted(item), `Resumed publication ${item.transaction_id}.`)}
                      >
                        Resume
                      </button>
                      <button
                        type="button"
                        className="pl-btn pl-btn-small"
                        disabled={busy || !item.can_roll_back}
                        onClick={() =>
                          void actPub(
                            () => api.rollBackInterrupted(item),
                            `Rolled back publication ${item.transaction_id}.`,
                            `Roll back publication ${item.transaction_id}? Any files already changed in the staff folder are put back as they were.`,
                          )
                        }
                      >
                        Roll back
                      </button>
                    </div>
                  </>
                )}
              </li>
            ))}
          </ul>
        )}
      </div>

      <div className="pl-card">
        <h3>Interrupted saves recovery</h3>
        {recoveryReports.length === 0 ? (
          <p className="pl-muted">No recovery records found.</p>
        ) : (
          <ul className="pl-list">
            {recoveryReports.map((r) => (
              <li key={r.record} className="pl-row pl-row-static">
                <div className="pl-row-main">
                  <strong>{r.path}</strong>
                  <span>
                    {r.record} · {recoveryStatusDescription(r.status)}
                  </span>
                </div>
                <div className="pl-actions-row" style={{ marginTop: 0 }}>
                  {onOpen && (
                    <button type="button" className="pl-btn pl-btn-small" onClick={() => onOpen(r.path)}>
                      Open document
                    </button>
                  )}
                  {r.status === 'ReplacementPresent' && r.replacement_hash && (
                    <button type="button" className="pl-btn pl-btn-small pl-btn-primary" disabled={busy} onClick={() => void restoreSave(r)}>
                      Restore earlier version
                    </button>
                  )}
                </div>
              </li>
            ))}
          </ul>
        )}
      </div>
      <MoveRecoveryTools onChanged={onChanged} />
    </div>
  );
}
