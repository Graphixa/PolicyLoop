import { useMemo } from 'react';
import { Icon } from '../icons';
import { editedLabel, needsAttention, reviewLine, versionLine, type Attention } from './labels';
import { Empty, StateChip } from './ui';
import type { DocumentSummary, WorkspaceStatus } from './types';
import type { View } from './nav';

const attentionText = (a: Attention, today: string) => {
  switch (a.kind) {
    case 'awaiting':
      return 'Waiting for your approval';
    case 'problem':
      return a.summary.problem ?? 'Needs attention';
    default:
      return reviewLine(a.summary.review_status, a.summary.review_date, today);
  }
};

export function Home({
  workspace,
  summaries,
  publishedCount,
  today,
  onOpen,
  onNew,
  onView,
}: {
  workspace: WorkspaceStatus;
  summaries: DocumentSummary[];
  publishedCount: number;
  today: string;
  onOpen: (path: string) => void;
  onNew: () => void;
  onView: (view: View) => void;
}) {
  const attention = useMemo(() => needsAttention(summaries, today), [summaries, today]);
  const recent = useMemo(() => summaries.slice(0, 6), [summaries]);
  const drafts = useMemo(() => summaries.filter((s) => s.state === 'draft').length, [summaries]);
  const now = new Date();
  return (
    <div className="pl-page">
      <header className="pl-page-head">
        <div>
          <p className="pl-eyebrow">{workspace.name}</p>
          <h1>Home</h1>
        </div>
      </header>

      <section aria-label="Start" className="pl-tiles">
        <button type="button" className="pl-tile pl-tile-primary" onClick={onNew}>
          <Icon name="document" size={22} />
          <strong>New policy</strong>
          <span>Start from the collection template</span>
        </button>
        <button type="button" className="pl-tile" onClick={() => onView('library')}>
          <Icon name="library" size={22} />
          <strong>Library</strong>
          <span>
            {summaries.length} {summaries.length === 1 ? 'document' : 'documents'} · {drafts} {drafts === 1 ? 'draft' : 'drafts'}
          </span>
        </button>
        <button type="button" className="pl-tile" onClick={() => onView('published')}>
          <Icon name="publish" size={22} />
          <strong>Published</strong>
          <span>{publishedCount} live for staff</span>
        </button>
      </section>

      <section aria-labelledby="attention-h" className="pl-section">
        <h2 id="attention-h">Needs your attention</h2>
        {attention.length === 0 ? (
          <p className="pl-muted">Nothing needs attention. Review dates, approvals and problems will appear here.</p>
        ) : (
          <ul className="pl-list">
            {attention.map((a) => (
              <li key={`${a.kind}:${a.summary.path}`}>
                <button type="button" className="pl-row" onClick={() => onOpen(a.summary.path)}>
                  <span className={`pl-dot pl-dot-${a.kind}`} aria-hidden="true" />
                  <span className="pl-row-main">
                    <strong>{a.summary.title}</strong>
                    <span>{attentionText(a, today)}</span>
                  </span>
                  <span className="pl-row-go">Open</span>
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section aria-labelledby="recent-h" className="pl-section">
        <h2 id="recent-h">Recent</h2>
        {recent.length === 0 ? (
          <Empty title="No documents yet" action={<button type="button" className="pl-btn pl-btn-primary" onClick={onNew}>New policy</button>}>
            Create your first policy to get started.
          </Empty>
        ) : (
          <ul className="pl-list">
            {recent.map((s) => (
              <li key={s.path}>
                <button type="button" className="pl-row" onClick={() => onOpen(s.path)}>
                  <span className="pl-row-main">
                    <strong>{s.title}</strong>
                    <span>
                      {versionLine(s)} · {editedLabel(s.last_edited_unix, now)}
                    </span>
                  </span>
                  <StateChip state={s.state} />
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
