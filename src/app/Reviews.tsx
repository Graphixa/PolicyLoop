import { useEffect, useMemo, useState } from 'react';
import { useApi } from './api';
import { formatDate, reviewGroup, reviewLine, versionLine, type ReviewGroup } from './labels';
import { updateMetadata } from '../metadata';
import { Banner, Dialog, Empty, StateChip, message } from './ui';
import type { DocumentSummary } from './types';

const groups: { key: ReviewGroup; title: string }[] = [
  { key: 'overdue', title: 'Overdue' },
  { key: 'soon', title: 'Due within 30 days' },
  { key: 'later', title: 'Later' },
  { key: 'none', title: 'No review date' },
];
const collator = new Intl.Collator('en-AU');

export function Reviews({ summaries, today, onOpen, onChanged }: { summaries: DocumentSummary[]; today: string; onOpen: (path: string) => void; onChanged: () => void }) {
  const [editing, setEditing] = useState<DocumentSummary | null>(null);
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
          <p className="pl-muted">Every policy should have a date when it is next reviewed.</p>
        </div>
      </header>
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
    </div>
  );
}

export function ReviewDateDialog({ summary, onClose, onSaved }: { summary: DocumentSummary; onClose: () => void; onSaved: () => void }) {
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
