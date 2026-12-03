import { useCallback, useEffect, useState } from 'react';
import { useApi } from './api';
import { dateLabel, formatDate, reviewLine } from './labels';
import { RebuildDialog } from './RebuildDialog';
import { Banner, Dialog, Empty, message } from './ui';
import type { PublishedDocument, PublishedReviewEntry, StaffFileState } from './types';

const fileProblem: Record<StaffFileState, string | null> = {
  matching: null,
  missing: 'This file is missing from the staff folder.',
  conflicting: 'This file was changed outside PolicyLoop. Publishing a new version is blocked until you check it.',
};

export function Published({
  items,
  today,
  collectionName,
  onOpen,
  onRecheck,
  pathFor,
}: {
  items: PublishedDocument[];
  today: string;
  collectionName: (id: string | null) => string;
  onOpen: (path: string) => void;
  onRecheck: () => void;
  pathFor: (id: string) => string | null;
}) {
  const api = useApi();
  const [error, setError] = useState('');
  const [status, setStatus] = useState('');
  const [rebuildMode, setRebuildMode] = useState<'batch' | 'theme' | null>(null);
  const [reminders, setReminders] = useState<PublishedReviewEntry[]>([]);
  const [reviews, setReviews] = useState<PublishedReviewEntry[] | null>(null);
  const [restoring, setRestoring] = useState<{ transactionId: string; outputName: string; title: string } | null>(null);
  const [restoreBusy, setRestoreBusy] = useState(false);

  const loadReminders = useCallback(async () => {
    try {
      setReminders(await api.publishedReminders(today));
    } catch {
      setReminders([]);
    }
  }, [api, today]);

  useEffect(() => {
    void loadReminders();
  }, [loadReminders, items]);

  async function toggleSchedule() {
    if (reviews) {
      setReviews(null);
      return;
    }
    setError('');
    try {
      setReviews(await api.publishedReviews(today));
    } catch (e) {
      setError(message(e));
    }
  }

  async function confirmRestoreMissing() {
    if (!restoring) return;
    setRestoreBusy(true);
    setError('');
    setStatus('');
    try {
      const renderer = restoring.outputName.endsWith('.pdf') ? await api.bundledTypst().catch(() => null) : null;
      await api.publicationRestoreMissing(restoring.transactionId, restoring.outputName, renderer);
      setStatus(`Restored missing staff file “${restoring.outputName}” from its verified archive.`);
      setRestoring(null);
      onRecheck();
    } catch (e) {
      setError(message(e));
    } finally {
      setRestoreBusy(false);
    }
  }

  const run = async (path: string, reveal: boolean) => {
    setError('');
    try {
      await api.openInShell(path, reveal);
    } catch (e) {
      setError(message(e));
    }
  };
  const problems = items.flatMap((i) => i.files.filter((f) => f.state !== 'matching').map((f) => ({ item: i, file: f })));

  return (
    <div className="pl-page">
      <header className="pl-page-head">
        <div>
          <h1>Published</h1>
          <p className="pl-muted">What staff can see right now.</p>
        </div>
        <div className="pl-actions-row" style={{ marginTop: 0 }}>
          <button type="button" className="pl-btn pl-btn-primary" onClick={() => setRebuildMode('batch')}>
            Rebuild all
          </button>
          <button
            type="button"
            className="pl-btn"
            disabled={items.length === 0}
            aria-label="Apply branding to published documents"
            onClick={() => setRebuildMode('theme')}
          >
            Apply branding
          </button>
          <button type="button" className="pl-btn" onClick={() => void toggleSchedule()}>
            {reviews ? 'Hide review schedule' : 'Published review schedule'}
          </button>
          <button type="button" className="pl-btn" onClick={onRecheck}>
            Check staff folder
          </button>
        </div>
      </header>
      {error && <Banner tone="danger">{error}</Banner>}
      {status && <Banner tone="success">{status}</Banner>}
      {reminders.length > 0 && (
        <Banner
          tone="warn"
          actions={
            !reviews && (
              <button type="button" className="pl-btn pl-btn-small" onClick={() => void toggleSchedule()}>
                View schedule
              </button>
            )
          }
        >
          {reminders.length === 1
            ? '1 published policy is overdue or due for review today.'
            : `${reminders.length} published policies are overdue or due for review today.`}
        </Banner>
      )}
      {problems.length > 0 && (
        <Banner tone="warn">
          {problems.length === 1 ? '1 file in the staff folder needs attention.' : `${problems.length} files in the staff folder need attention.`} See the highlighted documents below.
        </Banner>
      )}
      {reviews && (
        <section className="pl-section" aria-labelledby="pub-sched-h">
          <h2 id="pub-sched-h">Published review schedule</h2>
          {reviews.length === 0 ? (
            <p className="pl-muted">No published revisions recorded.</p>
          ) : (
            <div className="pl-table-wrap">
              <table className="pl-table">
                <thead>
                  <tr>
                    <th scope="col">Document</th>
                    <th scope="col">Revision</th>
                    <th scope="col">Transaction</th>
                    <th scope="col">Review date</th>
                    <th scope="col">Status</th>
                  </tr>
                </thead>
                <tbody>
                  {reviews.map((r) => (
                    <tr key={`${r.transaction_id}:${r.document_id}:${r.revision}`}>
                      <th scope="row">
                        {r.title}
                        <span className="pl-id">{r.document_id}</span>
                      </th>
                      <td>rev {r.revision}</td>
                      <td className="pl-mono">{r.transaction_id}</td>
                      <td>{r.review_date ? formatDate(r.review_date) : 'Not recorded'}</td>
                      <td className={r.status === 'overdue' ? 'pl-overdue' : undefined}>{r.status.replaceAll('_', ' ')}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </section>
      )}
      {items.length === 0 ? (
        <Empty title="Nothing is published yet">Approve a document, then publish it to make it visible to staff.</Empty>
      ) : (
        <ul className="pl-cards">
          {items.map((item) => {
            const path = pathFor(item.id);
            return (
              <li key={item.id} className="pl-card">
                <div className="pl-card-head">
                  <div>
                    <h2>
                      {path ? (
                        <button type="button" className="pl-link" onClick={() => onOpen(path)}>
                          {item.title}
                        </button>
                      ) : (
                        item.title
                      )}
                    </h2>
                    <p className="pl-muted">
                      {collectionName(item.collection)} · v{item.version} · Published {dateLabel(item.published_at_unix)}
                    </p>
                  </div>
                  <p className={item.review_status === 'overdue' ? 'pl-overdue' : 'pl-muted'}>
                    {item.review_date ? `Review ${formatDate(item.review_date)} · ` : ''}
                    {reviewLine(item.review_status, item.review_date, today)}
                  </p>
                </div>
                <ul className="pl-files">
                  {item.files.map((file) => (
                    <li key={file.output_name}>
                      <span className="pl-file-name">{file.output_name}</span>
                      {fileProblem[file.state] ? (
                        <>
                          <span className="pl-problem">{fileProblem[file.state]}</span>
                          {file.state === 'missing' && (
                            <button
                              type="button"
                              className="pl-btn pl-btn-small"
                              onClick={() => setRestoring({ transactionId: item.transaction_id, outputName: file.output_name, title: item.title })}
                            >
                              Restore missing file
                            </button>
                          )}
                        </>
                      ) : (
                        <>
                          <button type="button" className="pl-btn pl-btn-small" onClick={() => void run(file.path, false)}>
                            Open
                          </button>
                          <button type="button" className="pl-btn pl-btn-small" onClick={() => void run(file.path, true)}>
                            Show in folder
                          </button>
                        </>
                      )}
                    </li>
                  ))}
                </ul>
              </li>
            );
          })}
        </ul>
      )}
      {rebuildMode && (
        <RebuildDialog
          mode={rebuildMode}
          onClose={() => setRebuildMode(null)}
          onCompleted={() => {
            void loadReminders();
            onRecheck();
          }}
        />
      )}
      {restoring && (
        <Dialog
          title="Restore missing staff file"
          onClose={() => setRestoring(null)}
          footer={
            <>
              <button type="button" className="pl-btn" disabled={restoreBusy} onClick={() => setRestoring(null)}>
                Cancel
              </button>
              <button type="button" className="pl-btn pl-btn-primary" disabled={restoreBusy} onClick={() => void confirmRestoreMissing()}>
                {restoreBusy ? 'Restoring…' : 'Restore file'}
              </button>
            </>
          }
        >
          <p>
            Restore <span className="pl-mono">{restoring.outputName}</span> for <strong>{restoring.title}</strong> from its verified private archive? No other staff files will be overwritten.
          </p>
        </Dialog>
      )}
    </div>
  );
}
