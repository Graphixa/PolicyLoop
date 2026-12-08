import { useCallback, useEffect, useState } from 'react';
import { useApi } from './api';
import { Banner, message } from './ui';
import type { LinkedMoveArtifactState, MoveRecord, MoveRecordStatus } from './types';

function parentDir(path: string): string {
  const idx = path.lastIndexOf('/');
  return idx < 0 ? '' : path.slice(0, idx);
}

export function MoveRecoveryTools({ onChanged }: { onChanged?: () => void }) {
  const api = useApi();
  const [moves, setMoves] = useState<[string, MoveRecord, MoveRecordStatus][]>([]);
  const [migrations, setMigrations] = useState<string[]>([]);
  const [inspected, setInspected] = useState<{ id: string; progress: string[]; states: [string, LinkedMoveArtifactState][] } | null>(null);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState('');
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      const [m, lm] = await Promise.all([api.listMoveRecords(), api.listLinkedMigrations()]);
      setMoves(m);
      setMigrations(lm);
    } catch (e) {
      setError(message(e));
    }
  }, [api]);

  useEffect(() => {
    void load();
  }, [load]);

  async function inspect(id: string) {
    setBusy(true);
    setError('');
    try {
      const [states, progress] = await Promise.all([api.inspectLinkedMove(id), api.migrationProgress(id)]);
      setInspected({ id, states, progress });
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function act(fn: () => Promise<unknown>, doneText: string, inspectId?: string) {
    setBusy(true);
    setError('');
    setStatus('');
    try {
      await fn();
      setStatus(doneText);
      await load();
      if (inspectId) await inspect(inspectId);
      onChanged?.();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="pl-card" style={{ marginTop: 'var(--space-4)' }}>
      <h3>Document moves and migrations</h3>
      <p className="pl-muted">Inspect, retry or recover interrupted document moves and linked-reference migrations.</p>
      {error && <Banner tone="danger">{error}</Banner>}
      {status && <Banner tone="success">{status}</Banner>}

      <h4>Recorded moves</h4>
      {moves.length === 0 ? (
        <p className="pl-muted">No unlinked move records found.</p>
      ) : (
        <ul className="pl-list" style={{ marginBottom: 'var(--space-4)' }}>
          {moves.map(([id, record, moveStatus]) => {
            const sameDir = parentDir(record.from) === parentDir(record.to);
            return (
              <li key={id} className="pl-row pl-row-static">
                <div className="pl-row-main">
                  <strong>
                    {record.from} → {record.to}
                  </strong>
                  <span>
                    {id} · {moveStatus}
                  </span>
                </div>
                <div className="pl-actions-row" style={{ marginTop: 0 }}>
                  {moveStatus === 'SourceOnly' && (
                    <button
                      type="button"
                      className="pl-btn pl-btn-small pl-btn-primary"
                      disabled={busy}
                      onClick={() => {
                        if (!window.confirm(`Retry moving “${record.from}” to “${record.to}” without overwriting the destination?`)) return;
                        void act(() => api.retryMove(id), `Retried move ${record.from} → ${record.to}.`);
                      }}
                    >
                      Retry move
                    </button>
                  )}
                  {moveStatus === 'BothMatching' && sameDir && (
                    <button
                      type="button"
                      className="pl-btn pl-btn-small pl-btn-primary"
                      disabled={busy}
                      onClick={() => {
                        if (!window.confirm(`Complete interrupted rename from “${record.from}” to “${record.to}”? Both paths currently hold identical bytes.`)) return;
                        void act(() => api.resumeRenameDocument(record.from, record.to, record.hash), `Completed interrupted rename to ${record.to}.`);
                      }}
                    >
                      Complete interrupted rename
                    </button>
                  )}
                </div>
              </li>
            );
          })}
        </ul>
      )}

      <h4>Linked-reference migrations</h4>
      {migrations.length === 0 ? (
        <p className="pl-muted">No linked-reference migrations found.</p>
      ) : (
        <ul className="pl-list">
          {migrations.map((id) => (
            <li key={id} className="pl-interrupted">
              <div className="pl-actions-row" style={{ marginTop: 0, justifyContent: 'space-between' }}>
                <strong className="pl-mono">{id}</strong>
                <div className="pl-actions-row" style={{ marginTop: 0 }}>
                  <button type="button" className="pl-btn pl-btn-small" disabled={busy} onClick={() => void inspect(id)}>
                    Inspect
                  </button>
                  <button
                    type="button"
                    className="pl-btn pl-btn-small pl-btn-primary"
                    disabled={busy}
                    onClick={() => {
                      if (!window.confirm(`Resume linked migration ${id}?`)) return;
                      void act(() => api.resumeLinkedMove(id), `Resumed migration ${id}.`, id);
                    }}
                  >
                    Resume migration
                  </button>
                  <button
                    type="button"
                    className="pl-btn pl-btn-small"
                    disabled={busy}
                    onClick={() => {
                      if (!window.confirm(`Restore captured original documents for ${id}? The destination file is retained for manual reconciliation.`)) return;
                      void act(() => api.rollbackLinkedMove(id), `Restored originals for migration ${id}.`, id);
                    }}
                  >
                    Restore originals
                  </button>
                  <button
                    type="button"
                    className="pl-btn pl-btn-small"
                    disabled={busy}
                    onClick={() => {
                      if (!window.confirm(`Acknowledge that migration ${id} has been manually reconciled?`)) return;
                      void act(() => api.acknowledgeMigration(id), `Acknowledged migration ${id}.`, id);
                    }}
                  >
                    Acknowledge reconciled
                  </button>
                </div>
              </div>
              {inspected?.id === id && (
                <div style={{ marginTop: 'var(--space-2)' }}>
                  <p className="pl-muted" style={{ margin: '0 0 4px' }}>
                    Progress: {inspected.progress.length ? inspected.progress.join(' → ') : 'Reserved only'}
                  </p>
                  <ul className="pl-diag-list">
                    {inspected.states.map(([p, st]) => (
                      <li key={p}>
                        <span className="pl-mono">{p}</span>: {st}
                      </li>
                    ))}
                  </ul>
                </div>
              )}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
