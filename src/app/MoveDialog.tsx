import { useEffect, useState } from 'react';
import { useApi } from './api';
import { Banner, Dialog, message } from './ui';
import type { LinkedMovePlan, MovePreflight } from './types';

let moveSeq = 0;
function makeMoveId(prefix: string): string {
  moveSeq += 1;
  return `${prefix}-${Date.now().toString(36)}-${moveSeq}`.toLowerCase().replace(/[^a-z0-9-]/g, '-').slice(0, 80);
}

type PreviewState =
  | { kind: 'unlinked'; preflight: MovePreflight }
  | { kind: 'linked'; plan: LinkedMovePlan; digest: string }
  | { kind: 'blocked'; to: string; blockers: string[] };

export function MoveDialog({
  from,
  expected,
  title,
  onClose,
  onMoved,
}: {
  from: string;
  expected?: number[];
  title: string;
  onClose: () => void;
  onMoved: (from: string, to: string) => void;
}) {
  const api = useApi();
  const [hash, setHash] = useState<number[] | null>(expected ? [...expected] : null);
  const [to, setTo] = useState(from);
  const [preview, setPreview] = useState<PreviewState | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [done, setDone] = useState<{ from: string; to: string; txId: string; rewrites: number } | null>(null);

  useEffect(() => {
    if (expected) {
      setHash([...expected]);
      return;
    }
    let alive = true;
    api.readDocument(from).then(
      (snap) => alive && setHash(snap.hash),
      (e) => alive && setError(message(e)),
    );
    return () => {
      alive = false;
    };
  }, [api, from, expected]);

  async function runPreview() {
    if (!hash || !to.trim()) return;
    setBusy(true);
    setError('');
    setPreview(null);
    try {
      const target = to.trim();
      const preflight = await api.movePreflight(from, target, hash);
      if (preflight.blockers.length === 0) {
        setPreview({ kind: 'unlinked', preflight });
        return;
      }
      const [plan, digest] = await api.linkedMovePreview(from, target, hash);
      if (plan.blockers.length > 0) {
        setPreview({ kind: 'blocked', to: plan.to, blockers: plan.blockers });
      } else {
        setPreview({ kind: 'linked', plan, digest });
      }
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function executeMove() {
    if (!hash || !preview || preview.kind === 'blocked') return;
    setBusy(true);
    setError('');
    if (preview.kind === 'unlinked') {
      const txId = makeMoveId('mv');
      try {
        await api.moveUnlinkedDocument(txId, from, preview.preflight.to, hash);
        setDone({ from, to: preview.preflight.to, txId, rewrites: 0 });
        onMoved(from, preview.preflight.to);
      } catch (e) {
        setError(`${message(e)} Check Settings → Maintenance → Move recovery if the move was interrupted.`);
      } finally {
        setBusy(false);
      }
      return;
    }
    const txId = makeMoveId('lm');
    let reserved = false;
    try {
      await api.reserveLinkedMove(txId, from, preview.plan.to, hash, preview.digest);
      reserved = true;
      await api.executeLinkedMove(txId);
      setDone({ from, to: preview.plan.to, txId, rewrites: preview.plan.rewrites.length });
      onMoved(from, preview.plan.to);
    } catch (e) {
      setError(
        reserved
          ? `${message(e)} Migration ${txId} was reserved — open Settings → Maintenance → Move recovery to resume or restore originals.`
          : message(e),
      );
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog
      title={done ? 'Document moved' : `Move or rename “${title}”`}
      onClose={onClose}
      footer={
        done ? (
          <button type="button" className="pl-btn pl-btn-primary" onClick={onClose}>
            Done
          </button>
        ) : (
          <>
            <button type="button" className="pl-btn" onClick={onClose}>
              Cancel
            </button>
            {preview && preview.kind !== 'blocked' && (
              <button type="button" className="pl-btn pl-btn-primary" disabled={busy} onClick={() => void executeMove()}>
                {busy ? 'Moving…' : preview.kind === 'linked' ? 'Confirm linked move' : 'Confirm move'}
              </button>
            )}
          </>
        )
      }
    >
      {done ? (
        <>
          <Banner tone="success">
            Moved <strong>{done.from}</strong> to <strong>{done.to}</strong>.
          </Banner>
          <dl className="pl-facts">
            <dt>Previous path</dt>
            <dd className="pl-mono">{done.from}</dd>
            <dt>New path</dt>
            <dd className="pl-mono">{done.to}</dd>
            <dt>Links updated</dt>
            <dd>{done.rewrites}</dd>
            <dt>Move record</dt>
            <dd className="pl-mono">{done.txId}</dd>
          </dl>
          <p className="pl-muted">Document history and ID stay linked to the immutable document ID.</p>
        </>
      ) : (
        <>
          <dl className="pl-facts">
            <dt>Current path</dt>
            <dd className="pl-mono">{from}</dd>
          </dl>
          <form
            onSubmit={(e) => {
              e.preventDefault();
              void runPreview();
            }}
          >
            <label className="pl-field">
              <span>New file path (relative to private content folder)</span>
              <input
                data-autofocus
                value={to}
                disabled={busy || !hash}
                onChange={(e) => {
                  setTo(e.target.value);
                  setPreview(null);
                  setError('');
                }}
                placeholder="e.g. clinical/hand-hygiene.md"
              />
              <small>Existing folders are required; existing files are never overwritten.</small>
            </label>
            <div className="pl-actions-row" style={{ marginTop: 0, marginBottom: 'var(--space-3)' }}>
              <button type="submit" className="pl-btn" disabled={busy || !hash || !to.trim() || to.trim() === from}>
                {busy ? 'Checking…' : 'Preview move'}
              </button>
            </div>
          </form>

          {error && <Banner tone="danger">{error}</Banner>}

          {preview?.kind === 'blocked' && (
            <Banner tone="danger">
              <strong>Move blocked for {preview.to}:</strong>
              <ul style={{ margin: '6px 0 0', paddingInlineStart: '1.2em' }}>
                {preview.blockers.map((b, i) => (
                  <li key={i}>{b}</li>
                ))}
              </ul>
            </Banner>
          )}

          {preview?.kind === 'unlinked' && (
            <Banner tone="info">
              Ready to move <strong>{from}</strong> to <strong>{preview.preflight.to}</strong> ({preview.preflight.scanned} {preview.preflight.scanned === 1 ? 'document' : 'documents'} checked; no relative links require rewriting).
            </Banner>
          )}

          {preview?.kind === 'linked' && (
            <div>
              <Banner tone="warn">
                <strong>Linked move required</strong> — {preview.plan.rewrites.length} {preview.plan.rewrites.length === 1 ? 'document has' : 'documents have'} relative links that will be updated when moving to <strong>{preview.plan.to}</strong>. Any rewritten document returns to Draft in your private folder until approved again.
              </Banner>
              {preview.plan.rewrites.length > 0 && (
                <div className="pl-scroll-list">
                  <p style={{ margin: '0 0 6px', fontWeight: 600 }}>Documents with links to rewrite ({preview.plan.rewrites.length}):</p>
                  <ul style={{ margin: 0, paddingInlineStart: '1.2em' }}>
                    {preview.plan.rewrites.map((rw) => (
                      <li key={rw.document} className="pl-mono">
                        {rw.document}
                      </li>
                    ))}
                  </ul>
                </div>
              )}
            </div>
          )}
        </>
      )}
    </Dialog>
  );
}
