import { useEffect, useMemo, useState } from 'react';
import { useApi } from './api';
import { formatDate, reviewGroup, reviewLine, versionLine, type ReviewGroup } from './labels';
import { updateMetadata } from '../metadata';
import { Banner, Dialog, Empty, StateChip, message } from './ui';
import type { DocumentSummary, PublishedReviewEntry } from './types';

const groups: { key: ReviewGroup; title: string }[] = [
  { key: 'overdue', title: 'Overdue' },
  { key: 'soon', title: 'Due within 30 days' },
  { key: 'later', title: 'Later' },
  { key: 'none', title: 'No review date' },
];
const collator = new Intl.Collator('en-AU');

export function Reviews({ summaries, today, onOpen, onChanged }: { summaries: DocumentSummary[]; today: string; onOpen: (path: string) => void; onChanged: () => void }) {
  const api = useApi();
  const [editing, setEditing] = useState<DocumentSummary | null>(null);
  const [exportingCsv, setExportingCsv] = useState(false);
  const [reminders, setReminders] = useState<PublishedReviewEntry[]>([]);
  const [showReminders, setShowReminders] = useState(false);

  useEffect(() => {
    let alive = true;
    api.publishedReminders(today).then(
      (list) => alive && setReminders(list),
      () => alive && setReminders([]),
    );
    return () => {
      alive = false;
    };
  }, [api, today, summaries]);

  const grouped = useMemo(() => {
    const map: Record<ReviewGroup, DocumentSummary[]> = { overdue: [], soon: [], later: [], none: [] };
    for (const s of summaries) {
      if (s.problem !== null) continue;
      map[reviewGroup(s.review_status, s.review_date, today)].push(s);
    }
    for (const key of Object.keys(map) as ReviewGroup[]) {
      map[key].sort((a, b) => (a.review_date ?? '').localeCompare(b.review_date ?? '') || collator.compare(a.title, b.title));
    }
    return map;
  }, [summaries, today]);

  return (
    <div className="pl-page">
      <header className="pl-page-head">
        <div>
          <h1>Review dates</h1>
          <p className="pl-muted">Working-copy review schedules. Published staff copies keep the review date from their approved snapshot.</p>
        </div>
        <button type="button" className="pl-btn" onClick={() => setExportingCsv(true)}>
          Export register (CSV)
        </button>
      </header>
      {reminders.length > 0 && (
        <Banner
          tone="warn"
          actions={
            <button type="button" className="pl-btn pl-btn-small" onClick={() => setShowReminders((v) => !v)}>
              {showReminders ? 'Hide published reminders' : 'Show published reminders'}
            </button>
          }
        >
          {reminders.length === 1 ? '1 published policy is overdue or due for review today.' : `${reminders.length} published policies are overdue or due for review today.`}
        </Banner>
      )}
      {showReminders && reminders.length > 0 && (
        <section className="pl-section" aria-labelledby="pub-rem-h">
          <h2 id="pub-rem-h">Published review reminders</h2>
          <div className="pl-table-wrap">
            <table className="pl-table">
              <thead>
                <tr>
                  <th scope="col">Document</th>
                  <th scope="col">Revision</th>
                  <th scope="col">Review date</th>
                  <th scope="col">Status</th>
                </tr>
              </thead>
              <tbody>
                {reminders.map((r) => (
                  <tr key={`${r.transaction_id}:${r.document_id}:${r.revision}`}>
                    <th scope="row">
                      {r.title}
                      <span className="pl-id">{r.document_id}</span>
                    </th>
                    <td>rev {r.revision}</td>
                    <td>{r.review_date ? formatDate(r.review_date) : 'Not recorded'}</td>
                    <td className={r.status === 'overdue' ? 'pl-overdue' : undefined}>{r.status.replaceAll('_', ' ')}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}
      {summaries.length === 0 && <Empty title="No documents yet">Review dates will appear here once you create policies.</Empty>}
      {groups.map(({ key, title }) => {
        const list = grouped[key];
        if (!list.length) return null;
        return (
          <section key={key} className="pl-section" aria-labelledby={`rev-${key}`}>
            <h2 id={`rev-${key}`}>
              {title} <span className="pl-count">{list.length}</span>
            </h2>
            <ul className="pl-list">
              {list.map((s) => (
                <li key={s.path} className="pl-row pl-row-static">
                  <button type="button" className="pl-link pl-row-main" onClick={() => onOpen(s.path)}>
                    <strong>{s.title}</strong>
                    <span>
                      {s.review_date ? `${formatDate(s.review_date)} · ` : ''}
                      {reviewLine(s.review_status, s.review_date, today)}
                    </span>
                  </button>
                  <StateChip state={s.state} />
                  <button type="button" className="pl-btn pl-btn-small" onClick={() => setEditing(s)} aria-label={`Set review date for ${s.title}`}>
                    Set review date
                  </button>
                </li>
              ))}
            </ul>
          </section>
        );
      })}
      {editing && (
        <ReviewDateDialog
          summary={editing}
          onClose={() => setEditing(null)}
          onSaved={() => {
            setEditing(null);
            onChanged();
          }}
        />
      )}
      {exportingCsv && <RegisterDialog onClose={() => setExportingCsv(false)} />}
    </div>
  );
}

function ReviewDateDialog({ summary, onClose, onSaved }: { summary: DocumentSummary; onClose: () => void; onSaved: () => void }) {
  const api = useApi();
  const [value, setValue] = useState(summary.review_date && /^\d{4}-\d{2}-\d{2}$/.test(summary.review_date) ? summary.review_date : '');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  useEffect(() => setError(''), [value]);
  const changesWording = summary.state !== 'draft';

  async function save() {
    setBusy(true);
    try {
      const snapshot = await api.readDocument(summary.path);
      const next = updateMetadata(snapshot.text, 'review_date', value);
      if (next !== snapshot.text) await api.saveDocument(summary.path, snapshot.hash, next);
      onSaved();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog
      title="Set review date"
      onClose={onClose}
      footer={
        <>
          <button type="button" className="pl-btn" onClick={onClose}>
            Cancel
          </button>
          <button type="button" className="pl-btn pl-btn-primary" disabled={busy || !value} onClick={() => void save()}>
            Set review date
          </button>
        </>
      }
    >
      <p>
        <strong>{summary.title}</strong> · {versionLine(summary)}
      </p>
      <label className="pl-field">
        <span>Next review date</span>
        <input data-autofocus type="date" value={value} onChange={(e) => setValue(e.target.value)} />
      </label>
      {changesWording && value !== summary.review_date && (
        <Banner tone="info">
          The review date is part of the document, so this creates a new draft. Staff keep seeing v{summary.live_version ?? '—'} until you approve and publish it.
        </Banner>
      )}
      {error && <Banner tone="danger">{error}</Banner>}
    </Dialog>
  );
}

function RegisterDialog({ onClose }: { onClose: () => void }) {
  const api = useApi();
  const [csv, setCsv] = useState('');
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [downloaded, setDownloaded] = useState(false);

  useEffect(() => {
    let alive = true;
    api.documentRegister().then(
      (text) => {
        if (!alive) return;
        setCsv(text);
        setLoading(false);
      },
      (e) => {
        if (!alive) return;
        setError(message(e));
        setLoading(false);
      },
    );
    return () => {
      alive = false;
    };
  }, [api]);

  function download() {
    if (!csv) return;
    if (typeof URL.createObjectURL === 'function') {
      const url = URL.createObjectURL(new Blob([csv], { type: 'text/csv;charset=utf-8' }));
      const a = document.createElement('a');
      a.href = url;
      a.download = 'policyloop-register.csv';
      a.click();
      window.setTimeout(() => URL.revokeObjectURL(url), 1000);
    }
    setDownloaded(true);
  }

  return (
    <Dialog
      title="Policy register (CSV)"
      wide
      onClose={onClose}
      footer={
        <>
          <button type="button" className="pl-btn" onClick={onClose}>
            Close
          </button>
          <button type="button" className="pl-btn pl-btn-primary" disabled={loading || !!error || !csv} onClick={download}>
            Download CSV
          </button>
        </>
      }
    >
      <p className="pl-muted">Private register of documents in this workspace. Spreadsheet formula prefixes are neutralised automatically.</p>
      {loading && <p role="status">Generating register…</p>}
      {error && <Banner tone="danger">{error}</Banner>}
      {downloaded && <Banner tone="success">CSV register prepared for download as policyloop-register.csv.</Banner>}
      {!loading && !error && (
        <label className="pl-field">
          <span>CSV preview</span>
          <textarea data-autofocus readOnly rows={10} value={csv} className="pl-mono" />
        </label>
      )}
    </Dialog>
  );
}
