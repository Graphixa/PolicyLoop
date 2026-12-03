import { useEffect, useMemo, useState } from 'react';
import { useApi } from './api';
import { addMonths, slugify, suggestId, uniquePath } from './labels';
import { Banner, Dialog, message } from './ui';
import type { CollectionEntry, DocumentSummary } from './types';

export function NewPolicyDialog({
  summaries,
  today,
  defaultOwner,
  onClose,
  onCreated,
}: {
  summaries: DocumentSummary[];
  today: string;
  defaultOwner: string;
  onClose: () => void;
  onCreated: (path: string) => void;
}) {
  const api = useApi();
  const [collections, setCollections] = useState<CollectionEntry[] | null>(null);
  const [collection, setCollection] = useState('');
  const [newName, setNewName] = useState('');
  const [title, setTitle] = useState('');
  const [id, setId] = useState('');
  const [idTouched, setIdTouched] = useState(false);
  const [owner, setOwner] = useState(defaultOwner);
  const [review, setReview] = useState('');
  const [reviewTouched, setReviewTouched] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  useEffect(() => {
    void api.collections().then(
      (list) => {
        setCollections(list);
        setCollection((c) => c || list[0]?.id || '');
      },
      (e) => {
        setCollections([]);
        setError(message(e));
      },
    );
  }, [api]);

  const current = collections?.find((c) => c.id === collection);
  const ids = useMemo(() => summaries.map((s) => s.id), [summaries]);
  const idBasis = collection || (newName.trim() ? slugify(newName) : 'policy');
  useEffect(() => {
    if (!idTouched) setId(suggestId(idBasis, ids));
  }, [idBasis, ids, idTouched]);
  useEffect(() => {
    if (!reviewTouched && current) setReview(addMonths(today, current.schema.review_interval_months));
  }, [current, today, reviewTouched]);

  const needsCollection = collections !== null && collections.length === 0;
  const duplicateId = !!id && ids.includes(id.trim());
  const problem = duplicateId ? 'Another document already uses this ID.' : '';
  const ready = title.trim() && id.trim() && (needsCollection ? newName.trim() : collection) && !duplicateId;

  async function create() {
    setBusy(true);
    setError('');
    try {
      let target = collection;
      if (needsCollection) {
        target = slugify(newName);
        await api.createCollection(target, newName.trim(), 12);
      }
      const fields: Record<string, string> = {};
      if (owner.trim()) fields.owner = owner.trim();
      const when = review || addMonths(today, 12);
      fields.review_date = when;
      const path = uniquePath(title, summaries.map((s) => s.path));
      await api.createPolicy({ path, id: id.trim(), title: title.trim(), collection: target, fields });
      onCreated(path);
    } catch (e) {
      setError(message(e));
      setBusy(false);
    }
  }

  return (
    <Dialog
      title="New policy"
      onClose={onClose}
      footer={
        <>
          <button type="button" className="pl-btn" onClick={onClose}>
            Cancel
          </button>
          <button type="button" className="pl-btn pl-btn-primary" disabled={busy || !ready} onClick={() => void create()}>
            {busy ? 'Creating…' : 'Create draft'}
          </button>
        </>
      }
    >
      <form
        className="pl-form"
        onSubmit={(e) => {
          e.preventDefault();
          if (ready && !busy) void create();
        }}
      >
        <label className="pl-field">
          <span>Title</span>
          <input data-autofocus value={title} onChange={(e) => setTitle(e.target.value)} placeholder="Hand hygiene" />
        </label>
        {needsCollection ? (
          <label className="pl-field">
            <span>Collection name</span>
            <input value={newName} onChange={(e) => setNewName(e.target.value)} placeholder="Clinical care" />
            <small>Collections group related policies. You do not have any yet, so this creates the first one.</small>
          </label>
        ) : (
          <label className="pl-field">
            <span>Collection</span>
            <select value={collection} onChange={(e) => setCollection(e.target.value)} disabled={collections === null}>
              {(collections ?? []).map((c) => (
                <option key={c.id} value={c.id}>
                  {c.schema.name}
                </option>
              ))}
            </select>
          </label>
        )}
        <div className="pl-form-row">
          <label className="pl-field">
            <span>Document ID</span>
            <input
              value={id}
              onChange={(e) => {
                setId(e.target.value);
                setIdTouched(true);
              }}
              aria-invalid={duplicateId}
            />
          </label>
          <label className="pl-field">
            <span>Owner</span>
            <input value={owner} onChange={(e) => setOwner(e.target.value)} placeholder="Practice manager" />
          </label>
        </div>
        <label className="pl-field">
          <span>Next review date</span>
          <input
            type="date"
            value={review}
            onChange={(e) => {
              setReview(e.target.value);
              setReviewTouched(true);
            }}
          />
          <small>Suggested from the collection’s review interval.</small>
        </label>
        {problem && <Banner tone="warn">{problem}</Banner>}
        {error && <Banner tone="danger">{error}</Banner>}
        <button type="submit" hidden />
      </form>
    </Dialog>
  );
}
