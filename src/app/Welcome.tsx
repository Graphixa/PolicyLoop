import { useEffect, useState } from 'react';
import { FolderField } from '../FolderField';
import { useApi } from './api';
import { Banner, message } from './ui';
import type { RecentWorkspace, WorkspaceStatus } from './types';

/** First screen when no workspace is open: recent workspaces, open, create, or restore from backup. */
export function Welcome({ onOpened }: { onOpened: (status: WorkspaceStatus) => void }) {
  const api = useApi();
  const [recent, setRecent] = useState<RecentWorkspace[]>([]);
  const [mode, setMode] = useState<'open' | 'create'>('open');
  const [source, setSource] = useState('');
  const [output, setOutput] = useState('');
  const [name, setName] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  // Restore from backup (requires workspace closed).
  const [backupPath, setBackupPath] = useState('');
  const [restoreSource, setRestoreSource] = useState('');
  const [restoreStaff, setRestoreStaff] = useState('');
  const [restoreNote, setRestoreNote] = useState('');
  const [restoreError, setRestoreError] = useState('');
  const [restoreTargetItems, setRestoreTargetItems] = useState<[string, string][] | null>(null);

  useEffect(() => {
    void api.recentWorkspaces().then(setRecent, () => setRecent([]));
  }, [api]);

  async function enter(action: () => Promise<unknown>, fallback: { source: string; output: string }) {
    setBusy(true);
    setError('');
    try {
      await action();
      const status = (await api.status()) ?? { name: name || 'Workspace', ...fallback };
      await api.rememberWorkspace({ name: status.name, source: status.source, output: status.output }).catch(() => undefined);
      onOpened(status);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function checkRestoreTarget() {
    setRestoreError('');
    setRestoreNote('');
    try {
      const items = await api.inspectRestoreTarget(backupPath.trim(), restoreSource.trim());
      setRestoreTargetItems(items);
    } catch (e) {
      setRestoreError(message(e));
    }
  }

  async function runRestore() {
    setBusy(true);
    setRestoreError('');
    setRestoreNote('');
    try {
      await api.restoreBackup(backupPath.trim(), restoreSource.trim(), restoreStaff.trim());
      setRestoreNote('Backup restored. You can now open the restored folders above.');
      setSource(restoreSource.trim());
      setOutput(restoreStaff.trim());
    } catch (e) {
      setRestoreError(message(e));
    } finally {
      setBusy(false);
    }
  }

  const openRecent = (w: RecentWorkspace) => enter(() => api.openWorkspace(w.source, w.output), w);
  const valid = source.trim() && output.trim() && (mode === 'open' || name.trim());

  return (
    <>
      <a className="pl-skip" href="#main">
        Skip to main content
      </a>
      <main id="main" tabIndex={-1} className="pl-welcome">
        <section className="pl-welcome-hero">
          <p className="pl-eyebrow">PolicyLoop</p>
          <h1>Write, approve and publish your policies.</h1>
          <p className="pl-lede">Everything stays on this computer. Staff see only what you publish.</p>
        </section>

        <div className="pl-welcome-grid">
          <section aria-labelledby="recent-h">
            <h2 id="recent-h">Recent workspaces</h2>
            {recent.length === 0 ? (
              <p className="pl-muted">Workspaces you open will appear here.</p>
            ) : (
              <ul className="pl-recent">
                {recent.map((w) => (
                  <li key={w.source}>
                    <button type="button" className="pl-recent-item" disabled={busy} onClick={() => void openRecent(w)}>
                      <strong>{w.name}</strong>
                      <span>{w.source}</span>
                    </button>
                    <button
                      type="button"
                      className="pl-btn pl-btn-quiet"
                      aria-label={`Remove ${w.name} from recent workspaces`}
                      onClick={() => void api.forgetWorkspace(w.source).then(() => setRecent((r) => r.filter((x) => x.source !== w.source)))}
                    >
                      Remove
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </section>

          <section aria-labelledby="workspace-h" className="pl-card">
            <div className="pl-segment" role="group" aria-label="Workspace action">
              <button type="button" aria-pressed={mode === 'open'} onClick={() => setMode('open')}>
                Open a workspace
              </button>
              <button type="button" aria-pressed={mode === 'create'} onClick={() => setMode('create')}>
                Create a workspace
              </button>
            </div>
            <h2 id="workspace-h" className="pl-sr-only">
              {mode === 'open' ? 'Open a workspace' : 'Create a workspace'}
            </h2>
            {mode === 'create' && (
              <label className="pl-field">
                <span>Organisation name</span>
                <input value={name} onChange={(e) => setName(e.target.value)} placeholder="Riverside Clinic" />
              </label>
            )}
            <FolderField label="Private folder" value={source} onChange={setSource} disabled={busy} hint="Drafts, history and approvals. Never shared with staff." />
            <FolderField label="Staff folder" value={output} onChange={setOutput} disabled={busy} hint="Published documents only. Staff open files from here." />
            {error && <Banner tone="danger">{error}</Banner>}
            <button
              type="button"
              className="pl-btn pl-btn-primary"
              disabled={busy || !valid}
              onClick={() =>
                void enter(
                  () => (mode === 'open' ? api.openWorkspace(source.trim(), output.trim()) : api.initialiseWorkspace(source.trim(), output.trim(), name.trim())),
                  { source: source.trim(), output: output.trim() },
                )
              }
            >
              {busy ? 'Working…' : mode === 'open' ? 'Open workspace' : 'Create workspace'}
            </button>
          </section>
        </div>

        <details className="pl-restore-box">
          <summary>Restore a workspace from a backup</summary>
          <p className="pl-muted">Restoring verifies the backup manifest and writes files to clean private and staff folders.</p>
          <FolderField label="Backup folder" value={backupPath} onChange={setBackupPath} disabled={busy} />
          <FolderField label="Destination private folder" value={restoreSource} onChange={setRestoreSource} disabled={busy} />
          <FolderField label="Destination staff folder" value={restoreStaff} onChange={setRestoreStaff} disabled={busy} />
          {restoreError && <Banner tone="danger">{restoreError}</Banner>}
          {restoreNote && <Banner tone="success">{restoreNote}</Banner>}
          <div className="pl-actions-row">
            <button type="button" className="pl-btn" disabled={busy || !backupPath.trim() || !restoreSource.trim()} onClick={() => void checkRestoreTarget()}>
              Inspect destination
            </button>
            <button
              type="button"
              className="pl-btn pl-btn-primary"
              disabled={busy || !backupPath.trim() || !restoreSource.trim() || !restoreStaff.trim()}
              onClick={() => void runRestore()}
            >
              Restore backup
            </button>
          </div>
          {restoreTargetItems && (
            <p className="pl-muted" style={{ marginTop: 8 }}>
              Destination check: {restoreTargetItems.length} files inspected ({restoreTargetItems.filter(([, s]) => s !== 'matching').length} differing).
            </p>
          )}
        </details>
      </main>
    </>
  );
}
