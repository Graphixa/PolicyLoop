import { useMemo, useState } from 'react';
import { useApi } from './api';
import { editedLabel, formatDate, reviewLine, stateLabel, versionCell } from './labels';
import { Banner, Empty, StateChip, message } from './ui';
import type { DocState, DocumentSummary } from './types';

type SortKey = 'title' | 'edited' | 'review';
const collator = new Intl.Collator('en-AU');

export function Library({
  summaries,
  today,
  collectionName,
  initialCollection,
  onOpen,
  onNew,
  onMove,
}: {
  summaries: DocumentSummary[];
  today: string;
  collectionName: (id: string | null) => string;
  initialCollection?: string;
  onOpen: (path: string) => void;
  onNew: () => void;
  onMove?: (summary: DocumentSummary) => void;
}) {
  const api = useApi();
  const [query, setQuery] = useState('');
  const [state, setState] = useState<DocState | ''>('');
  const [collection, setCollection] = useState(initialCollection ?? '');
  const [sort, setSort] = useState<{ key: SortKey; asc: boolean }>({ key: 'edited', asc: false });
  const [refId, setRefId] = useState('');
  const [refError, setRefError] = useState('');
  const [refBusy, setRefBusy] = useState(false);

  async function findById() {
    const id = refId.trim();
    if (!id) return;
    setRefBusy(true);
    setRefError('');
    try {
      const ref = await api.resolveDocumentReference(id);
      setRefId('');
      onOpen(ref.path);
    } catch (e) {
      setRefError(message(e));
    } finally {
      setRefBusy(false);
    }
  }

  const collections = useMemo(() => [...new Set(summaries.map((s) => s.collection).filter((c): c is string => !!c))].sort(), [summaries]);
  const rows = useMemo(() => {
    const q = query.trim().toLowerCase();
    const list = summaries.filter(
      (s) =>
        (!state || s.state === state) &&
        (!collection || s.collection === collection) &&
        (!q || `${s.title} ${s.id ?? ''} ${s.owner ?? ''}`.toLowerCase().includes(q)),
    );
    const dir = sort.asc ? 1 : -1;
    return [...list].sort((a, b) => {
      if (sort.key === 'title') return dir * collator.compare(a.title, b.title);
      if (sort.key === 'review') return dir * (a.review_date ?? '9999').localeCompare(b.review_date ?? '9999');
      return dir * (a.last_edited_unix - b.last_edited_unix);
    });
  }, [summaries, query, state, collection, sort]);
  const now = new Date();

  const header = (key: SortKey, label: string) => (
    <th scope="col" aria-sort={sort.key === key ? (sort.asc ? 'ascending' : 'descending') : 'none'}>
      <button type="button" className="pl-th-button" onClick={() => setSort((s) => ({ key, asc: s.key === key ? !s.asc : key !== 'edited' }))}>
        {label}
        <span aria-hidden="true">{sort.key === key ? (sort.asc ? ' ↑' : ' ↓') : ''}</span>
      </button>
    </th>
  );

  return (
    <div className="pl-page">
      <header className="pl-page-head">
        <h1>Library</h1>
        <button type="button" className="pl-btn pl-btn-primary" onClick={onNew}>
          New policy
        </button>
      </header>
      <div className="pl-filters" role="search">
        <label className="pl-field pl-grow">
          <span className="pl-sr-only">Search documents</span>
          <input type="search" placeholder="Search by title, ID or owner" value={query} onChange={(e) => setQuery(e.target.value)} />
        </label>
        <label className="pl-field">
          <span className="pl-sr-only">Status</span>
          <select value={state} onChange={(e) => setState(e.target.value as DocState | '')}>
            <option value="">All statuses</option>
            {(Object.keys(stateLabel) as DocState[]).map((s) => (
              <option key={s} value={s}>
                {stateLabel[s]}
              </option>
            ))}
          </select>
        </label>
        <label className="pl-field">
          <span className="pl-sr-only">Collection</span>
          <select value={collection} onChange={(e) => setCollection(e.target.value)}>
            <option value="">All collections</option>
            {collections.map((c) => (
              <option key={c} value={c}>
                {collectionName(c)}
              </option>
            ))}
          </select>
        </label>
        <form
          style={{ display: 'inline-flex', gap: 'var(--space-2)', alignItems: 'center' }}
          onSubmit={(e) => {
            e.preventDefault();
            void findById();
          }}
        >
          <label className="pl-field">
            <span className="pl-sr-only">Find by document ID</span>
            <input
              placeholder="Open by ID (e.g. CLI-001)"
              value={refId}
              disabled={refBusy}
              onChange={(e) => {
                setRefId(e.target.value);
                setRefError('');
              }}
            />
          </label>
          <button type="submit" className="pl-btn" disabled={refBusy || !refId.trim()}>
            Find by ID
          </button>
        </form>
      </div>
      {refError && <Banner tone="danger">{refError}</Banner>}
      {summaries.length === 0 ? (
        <Empty title="Your library is empty" action={<button type="button" className="pl-btn pl-btn-primary" onClick={onNew}>New policy</button>}>
          Create a policy to start writing.
        </Empty>
      ) : rows.length === 0 ? (
        <Empty title="No documents match">Try a different search or clear the filters.</Empty>
      ) : (
        <div className="pl-table-wrap">
          <table className="pl-table">
            <caption className="pl-sr-only">
              Documents ({rows.length} shown of {summaries.length})
            </caption>
            <thead>
              <tr>
                {header('title', 'Title')}
                <th scope="col">Collection</th>
                <th scope="col">Status</th>
                <th scope="col">Version</th>
                {header('review', 'Review date')}
                {header('edited', 'Edited')}
                {onMove && <th scope="col">Actions</th>}
              </tr>
            </thead>
            <tbody>
              {rows.map((s) => (
                <tr key={s.path}>
                  <th scope="row">
                    <button type="button" className="pl-link" onClick={() => onOpen(s.path)}>
                      {s.title}
                    </button>
                    {s.id && <span className="pl-id">{s.id}</span>}
                    {s.duplicate_id && <span className="pl-problem">Duplicate ID</span>}
                    {s.problem && <span className="pl-problem">{s.problem}</span>}
                  </th>
                  <td>{collectionName(s.collection)}</td>
                  <td>
                    <StateChip state={s.state} />
                  </td>
                  <td>{versionCell(s)}</td>
                  <td className={s.review_status === 'overdue' ? 'pl-overdue' : undefined} title={reviewLine(s.review_status, s.review_date, today)}>
                    {s.review_date ? formatDate(s.review_date) : '—'}
                  </td>
                  <td>{editedLabel(s.last_edited_unix, now)}</td>
                  {onMove && (
                    <td>
                      <button type="button" className="pl-btn pl-btn-small" aria-label={`Move or rename ${s.title}`} onClick={() => onMove(s)}>
                        Move
                      </button>
                    </td>
                  )}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
