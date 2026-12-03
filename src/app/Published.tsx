import { useState } from 'react';
import { useApi } from './api';
import { dateLabel, formatDate, reviewLine } from './labels';
import { Banner, Empty, message } from './ui';
import type { PublishedDocument, StaffFileState } from './types';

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
        <button type="button" className="pl-btn" onClick={onRecheck}>
          Check staff folder
        </button>
      </header>
      {error && <Banner tone="danger">{error}</Banner>}
      {problems.length > 0 && (
        <Banner tone="warn">
          {problems.length === 1 ? '1 file in the staff folder needs attention.' : `${problems.length} files in the staff folder need attention.`} See the highlighted documents below.
        </Banner>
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
                        <span className="pl-problem">{fileProblem[file.state]}</span>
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
    </div>
  );
}
