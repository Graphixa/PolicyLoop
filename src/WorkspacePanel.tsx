import { useState, useEffect, useRef, type ReactNode } from 'react';
import { PublicationPanel } from './PublicationPanel';
import { ImportPanel } from './ImportPanel';
import { GovernancePanel } from './GovernancePanel';
import { ConfigurationPanel } from './ConfigurationPanel';
import { OperationsPanel } from './OperationsPanel';
import { CollectionPanel } from './CollectionPanel';
import { invoke } from '@tauri-apps/api/core';
import { emptySession, type AppView, type DocumentPane, type WorkspaceSession } from './shell';
import { FolderField } from './FolderField';
import { Icon } from './icons';

type Snapshot = { text: string; hash: number[] };
type Entry = { path: string; title: string; id: string | null; duplicate_id: boolean };

export function WorkspacePanel({
  view,
  documentPane,
  onDocumentPane,
  onNavigate,
  onSessionChange,
  attach,
  onRead,
  onSaved,
  onBusy,
  disabled,
  buffer,
  dirty,
  editorSlot,
  metadataSlot,
}: {
  view: AppView;
  documentPane: DocumentPane;
  onDocumentPane: (pane: DocumentPane) => void;
  onNavigate: (view: AppView) => void;
  onSessionChange: (session: WorkspaceSession) => void;
  /** Present when the workspace was already opened by the main application. */
  attach?: { name: string; source: string; output: string };
  onRead: (source: string) => void;
  onSaved: (source: string) => void;
  onBusy: (busy: boolean) => void;
  disabled: boolean;
  buffer: string;
  dirty: boolean;
  editorSlot?: ReactNode;
  metadataSlot?: ReactNode;
}) {
  const [diagnostics, setDiagnostics] = useState<{ path: string; hash: string; items: { field: string; code: string; message: string }[] } | null>(null);
  const [source, setSource] = useState('');
  const [output, setOutput] = useState('');
  const [newName, setNewName] = useState('');
  const [name, setName] = useState('');
  const [entries, setEntries] = useState<Entry[]>([]);
  const [query, setQuery] = useState('');
  const [error, setError] = useState('');
  const [autosave, setAutosave] = useState(false);
  const [saveBlocked, setSaveBlocked] = useState(false);
  const [external, setExternal] = useState<{ path: string; snapshot: Snapshot } | null>(null);
  const [merged, setMerged] = useState('');
  const running = useRef(false);
  const [busy, setBusy] = useState(false);
  const [active, setActive] = useState<{ path: string; hash: number[] } | null>(null);
  const [reports, setReports] = useState<{ record: string; path: string; status: string; replacement_hash: number[] | null }[]>([]);
  const [reason, setReason] = useState('');
  const [reviewer, setReviewer] = useState('');
  const [reviewMessage, setReviewMessage] = useState('');
  const [register, setRegister] = useState('');
  const [dashboard, setDashboard] = useState<{ path: string; title: string; review_date: string | null; status: string }[] | null>(null);
  const [comparison, setComparison] = useState<{ number: number; buffer: string; changes: { line: number; before: string | null; after: string | null }[] } | null>(null);
  const [summary, setSummary] = useState('');
  const [history, setHistory] = useState<{ number: number; summary: string; source: string }[]>([]);
  const [newPath, setNewPath] = useState('');
  const [referenceId, setReferenceId] = useState('');
  const [moveId, setMoveId] = useState('');
  const [moves, setMoves] = useState<[string, { from: string; to: string; hash: number[] }, string][]>([]);
  const [moveReport, setMoveReport] = useState('');
  const [renamePath, setRenamePath] = useState('');
  const [assetReference, setAssetReference] = useState('');

  const activeEntry = entries.find((e) => e.path === active?.path) ?? null;

  useEffect(() => {
    const detach = () => {
      setActive(null);
      setHistory([]);
      setComparison(null);
      setAssetReference('');
    };
    window.addEventListener('policyloop-detach', detach);
    return () => window.removeEventListener('policyloop-detach', detach);
  }, []);

  useEffect(() => {
    onSessionChange({
      name,
      privatePath: source,
      staffPath: output,
      activePath: active?.path ?? null,
      activeId: activeEntry?.id ?? null,
      activeTitle: activeEntry?.title ?? null,
    });
  }, [name, source, output, active?.path, activeEntry?.id, activeEntry?.title, onSessionChange]);

  async function run(action: () => Promise<void>) {
    if (running.current) return;
    running.current = true;
    onBusy(true);
    setBusy(true);
    setError('');
    try {
      await action();
    } catch (e) {
      setError(String(e));
    } finally {
      running.current = false;
      setBusy(false);
      onBusy(false);
    }
  }

  const refresh = async () => setEntries(await invoke<Entry[]>('list_documents', { force: true }));

  useEffect(() => {
    if (!attach) return;
    setName(attach.name);
    setSource(attach.source);
    setOutput(attach.output);
    void refresh().catch((e) => setError(String(e)));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [attach?.source, attach?.output, attach?.name]);

  useEffect(() => {
    if (!name || busy || disabled) return;
    let cancelled = false;
    let ticking = false;
    const timer = window.setInterval(() => {
      if (ticking) return;
      ticking = true;
      void invoke<Entry[]>('list_documents', { force: false })
        .then((rows) => {
          if (!cancelled) setEntries(rows);
        })
        .catch((e) => {
          if (!cancelled) setError(String(e));
        })
        .finally(() => {
          ticking = false;
        });
    }, 5000);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, [name, busy, disabled]);

  useEffect(() => {
    setSaveBlocked(false);
    setExternal(null);
  }, [active?.path, name]);

  async function saveWorking() {
    if (!active) return;
    try {
      const saved = await invoke<Snapshot>('save_document', { path: active.path, expected: active.hash, text: buffer });
      setActive({ path: active.path, hash: saved.hash });
      onSaved(saved.text);
      setSaveBlocked(false);
      setExternal(null);
      await refresh();
    } catch (e) {
      setSaveBlocked(true);
      throw e;
    }
  }

  useEffect(() => {
    if (!autosave || saveBlocked || external || !active || !dirty || busy || disabled) return;
    const timer = window.setTimeout(() => void run(saveWorking), 2000);
    return () => window.clearTimeout(timer);
  }, [autosave, saveBlocked, external, active, dirty, busy, disabled, buffer]);

  async function openEntry(path: string) {
    if (dirty && !window.confirm('Discard unsaved editor changes?')) return;
    const snapshot = await invoke<Snapshot>('read_document', { path });
    setActive({ path, hash: snapshot.hash });
    setAssetReference('');
    setHistory([]);
    setComparison(null);
    onRead(snapshot.text);
    onNavigate('document');
  }

  function clearWorkspaceLocal() {
    setName('');
    setMoves([]);
    setMoveId('');
    setMoveReport('');
    setDiagnostics(null);
    setEntries([]);
    setReports([]);
    setRegister('');
    setDashboard(null);
    setActive(null);
    setHistory([]);
    setComparison(null);
    onSessionChange(emptySession);
    onNavigate('welcome');
  }

  const alert = error ? <p role="alert">{error}</p> : null;

  if (view === 'welcome' || (view === 'workspace' && !name)) {
    return (
      <section className="welcome-stage" aria-label="Welcome">
        <div className="welcome-intro">
          <p className="brand-hero">PolicyLoop</p>
          <h2 className="welcome-headline">Policies on this computer</h2>
          <p className="welcome-support">Author, approve and publish policies locally. Staff only see the separate output folder.</p>
        </div>
        <div className="path-pair">
          <div className="path-zone">
            <FolderField
              label="Private source folder"
              hint={
                <>
                  <Icon name="lock" size={16} /> Drafts, history and approvals. Never visible to staff.
                </>
              }
              value={source}
              onChange={setSource}
              disabled={busy || disabled}
              placeholder={'C:\\Policies\\source'}
            />
          </div>
          <div className="path-bridge" aria-hidden="true">
            <Icon name="arrow" size={20} />
            <span>Approved only</span>
          </div>
          <div className="path-zone">
            <FolderField
              label="Staff output folder"
              hint={
                <>
                  <Icon name="people" size={16} /> Published PDF and HTML only. Staff read this folder.
                </>
              }
              value={output}
              onChange={setOutput}
              disabled={busy || disabled}
              placeholder={'C:\\Policies\\staff'}
            />
          </div>
        </div>
        <p className="helper-text path-rule">These folders must not overlap. Drafts never appear in the staff folder.</p>
        <div className="cta-row">
          <button
            type="button"
            className="btn-primary btn-lg"
            disabled={busy || disabled || !source || !output}
            onClick={() =>
              void run(async () => {
                setName(await invoke<string>('open_workspace', { source, output }));
                await refresh();
                onNavigate('library');
              })
            }
          >
            Open workspace
          </button>
          {(!source || !output) && <p className="helper-text">Choose both folders to continue.</p>}
        </div>
        <div className="create-row">
          <label className="path-field compact">
            New workspace name
            <input value={newName} onChange={(e) => setNewName(e.target.value)} />
          </label>
          <button
            type="button"
            className="btn-secondary"
            disabled={busy || disabled || !source || !output || !newName}
            onClick={() =>
              void run(async () => {
                if (!window.confirm('Initialise the empty private directory?')) return;
                setName(await invoke<string>('initialise_workspace', { source, output, name: newName }));
                await refresh();
                onNavigate('library');
              })
            }
          >
            Create workspace
          </button>
        </div>
        {alert}
      </section>
    );
  }

  if (view === 'library') {
    return (
      <section className="view-library" aria-label="Library">
        <div className="library-toolbar">
          <label className="search-field">
            Search documents
            <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Title, ID or path" />
          </label>
          <button type="button" className="btn-secondary" disabled={busy || disabled} onClick={() => void run(refresh)}>
            Refresh
          </button>
        </div>
        <table className="library-table">
          <thead>
            <tr>
              <th scope="col">Title</th>
              <th scope="col">ID</th>
              <th scope="col">Path</th>
              <th scope="col">Action</th>
            </tr>
          </thead>
          <tbody>
            {entries
              .filter((e) => (e.title + ' ' + e.path + ' ' + (e.id ?? '')).toLowerCase().includes(query.toLowerCase()))
              .map((e) => (
                <tr key={e.path} className={e.duplicate_id ? 'has-warning' : undefined}>
                  <td>{e.title}</td>
                  <td>
                    {e.id ?? '—'}
                    {e.duplicate_id ? <span className="chip chip-accent"> Duplicate ID</span> : null}
                  </td>
                  <td>{e.path}</td>
                  <td>
                    <button type="button" className="btn-secondary" disabled={busy || disabled} onClick={() => void run(() => openEntry(e.path))}>
                      Open
                    </button>
                  </td>
                </tr>
              ))}
          </tbody>
        </table>
        {entries.length === 0 && <p className="empty-state">No documents yet. Open the tools below to prepare a collection draft or create a document.</p>}
        {alert}
        <details className="library-tools" open={entries.length === 0}>
          <summary>Collections, new documents and lookups</summary>
          <CollectionPanel
            disabled={busy || disabled}
            onDraft={(text) => {
              if (dirty && !window.confirm('Discard unsaved editor changes?')) return;
              setActive(null);
              setHistory([]);
              setComparison(null);
              onRead(text);
              onNavigate('document');
            }}
          />
          <div className="library-create">
            <label>
              New document path
              <input value={newPath} onChange={(e) => setNewPath(e.target.value)} placeholder="policy.md" />
            </label>
            <button
              type="button"
              className="btn-primary"
              disabled={busy || disabled || !newPath}
              onClick={() =>
                void run(async () => {
                  if (!window.confirm('Create a new workspace document from the current editor buffer?')) return;
                  const saved = await invoke<Snapshot>('create_document', { path: newPath, text: buffer });
                  setActive({ path: newPath, hash: saved.hash });
                  setHistory([]);
                  setComparison(null);
                  onSaved(saved.text);
                  setNewPath('');
                  await refresh();
                  onNavigate('document');
                })
              }
            >
              Create from editor
            </button>
            <label>
              Find by stable ID
              <input value={referenceId} onChange={(e) => setReferenceId(e.target.value)} />
            </label>
            <button
              type="button"
              className="btn-secondary"
              disabled={busy || disabled || !referenceId.trim()}
              onClick={() =>
                void run(async () => {
                  if (dirty && !window.confirm('Discard unsaved working edits?')) return;
                  const ref = await invoke<{ path: string }>('resolve_document_reference', { id: referenceId });
                  await openEntry(ref.path);
                })
              }
            >
              Open referenced document
            </button>
          </div>
        </details>
      </section>
    );
  }

  if (view === 'document') {
    return (
      <section className="view-document" aria-label="Document">
        <nav className="document-panes" aria-label="Document sections">
          {(
            [
              ['edit', 'Edit'],
              ['metadata', 'Metadata'],
              ['approve', 'Approve'],
              ['history', 'History'],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              className={documentPane === id ? 'pane-tab is-active' : 'pane-tab'}
              aria-current={documentPane === id ? 'page' : undefined}
              disabled={(disabled && id !== 'edit') || (!active && id !== 'edit' && id !== 'metadata')}
              onClick={() => onDocumentPane(id)}
            >
              {label}
            </button>
          ))}
        </nav>
        {!active && <p className="empty-state">Working buffer only — create or open a library document to save, approve or view history.</p>}
        {active && (
          <>
            <div className="document-status">
              <p role="status">{dirty ? 'Unsaved' : 'Saved'} · {active.path}</p>
              <label>
                <input type="checkbox" checked={autosave} onChange={(e) => setAutosave(e.target.checked)} /> Autosave after two seconds
              </label>
              <button type="button" className="btn-primary" disabled={busy || disabled || !dirty} onClick={() => void run(saveWorking)}>
                Save document
              </button>
              <button
                type="button"
                className="btn-secondary"
                disabled={busy || disabled}
                onClick={() =>
                  void run(async () => {
                    const snapshot = await invoke<Snapshot>('read_document', { path: active.path });
                    if (snapshot.hash.join(',') !== active.hash.join(',')) {
                      setExternal({ path: active.path, snapshot });
                      setMerged(buffer);
                      setSaveBlocked(true);
                    } else {
                      setExternal(null);
                      setSaveBlocked(false);
                    }
                  })
                }
              >
                Inspect external edits
              </button>
              <button
                type="button"
                className="btn-secondary"
                disabled={busy || disabled || dirty}
                onClick={() =>
                  void run(async () => {
                    setDiagnostics({ path: active.path, hash: active.hash.join(','), items: await invoke('metadata_diagnostics', { path: active.path }) });
                  })
                }
              >
                Validate saved metadata
              </button>
            </div>
            {saveBlocked && (
              <p role="alert">Automatic saving paused after a failed save. Working text is retained. Inspect the saved file before retrying.</p>
            )}
            {external && external.path === active.path && (
              <section className="reconcile-panel">
                <h3>External saved version</h3>
                <p>Working text has not been replaced. Export a draft copy before discarding changes.</p>
                <label>
                  Working version
                  <textarea readOnly value={buffer} rows={8} />
                </label>
                <label>
                  Manually reconciled version
                  <textarea value={merged} disabled={busy || disabled} onChange={(e) => setMerged(e.target.value)} rows={8} />
                </label>
                <button
                  type="button"
                  className="btn-primary"
                  disabled={busy || disabled}
                  onClick={() =>
                    void run(async () => {
                      if (!window.confirm('Save reconciled text against the inspected external version?')) return;
                      const saved = await invoke<Snapshot>('save_document', { path: external.path, expected: external.snapshot.hash, text: merged });
                      setActive({ path: external.path, hash: saved.hash });
                      onRead(saved.text);
                      setExternal(null);
                      setSaveBlocked(false);
                      await refresh();
                    })
                  }
                >
                  Save reconciled version
                </button>
                <textarea readOnly value={external.snapshot.text} rows={8} />
                <button
                  type="button"
                  className="btn-danger"
                  disabled={busy || disabled}
                  onClick={() =>
                    void run(async () => {
                      if (!window.confirm('Discard working edits and reload the latest saved file?')) return;
                      const snapshot = await invoke<Snapshot>('read_document', { path: external.path });
                      setActive({ path: external.path, hash: snapshot.hash });
                      onRead(snapshot.text);
                      setExternal(null);
                      setSaveBlocked(false);
                    })
                  }
                >
                  Reload latest saved version
                </button>
              </section>
            )}
            {!dirty && diagnostics && active.path === diagnostics.path && active.hash.join(',') === diagnostics.hash && (
              <section aria-label="Saved metadata diagnostics">
                {diagnostics.items.length === 0 ? (
                  <p role="status">No metadata issues detected.</p>
                ) : (
                  <ul>
                    {diagnostics.items.map((d) => (
                      <li key={d.field + ':' + d.code}>
                        {d.field}: {d.message}
                      </li>
                    ))}
                  </ul>
                )}
              </section>
            )}
          </>
        )}
        {documentPane === 'edit' && (
          <>
            {active && (
              <>
                <label>
                  Import raster asset
                  <input
                    type="file"
                    accept=".png,.jpg,.jpeg,.gif"
                    disabled={busy || disabled}
                    onChange={(e) => {
                      const file = e.target.files?.[0];
                      e.target.value = '';
                      if (!file || !active) return;
                      const path = active.path;
                      setAssetReference('');
                      void run(async () => {
                        if (file.size > 16 * 1024 * 1024) throw new Error('Asset exceeds 16 MiB limit');
                        const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
                        const destination = await invoke<string>('import_document_asset', { path, bytes });
                        setAssetReference('![Describe image](' + destination + ')');
                      });
                    }}
                  />
                </label>
                {assetReference && (
                  <label>
                    Imported Markdown reference (copy into source)
                    <input readOnly value={assetReference} />
                  </label>
                )}
              </>
            )}
            {editorSlot}
          </>
        )}
        {documentPane === 'metadata' && metadataSlot}
        {documentPane === 'approve' && active && (
          <GovernancePanel
            key={name + ':' + active.path}
            active={active}
            id={activeEntry?.id ?? null}
            dirty={dirty}
            disabled={busy || disabled}
            run={run}
          />
        )}
        {documentPane === 'history' && active && (
              <section className="history-panel">
                <h2>History & compare</h2>
                <label>
                  Revision summary
                  <input value={summary} onChange={(e) => setSummary(e.target.value)} />
                </label>
                <button
                  type="button"
                  className="btn-primary"
                  disabled={busy || disabled || dirty || !summary.trim()}
                  onClick={() =>
                    void run(async () => {
                      await invoke('checkpoint_document', { path: active.path, expected: active.hash, summary });
                      setSummary('');
                      setHistory([]);
                      setComparison(null);
                    })
                  }
                >
                  Create private checkpoint
                </button>
                <button
                  type="button"
                  className="btn-secondary"
                  disabled={busy || disabled || !activeEntry?.id}
                  onClick={() =>
                    void run(async () => {
                      if (activeEntry?.id) setHistory(await invoke('list_revisions', { id: activeEntry.id }));
                    })
                  }
                >
                  View revision history
                </button>
                <label>
                  Local reviewer
                  <input value={reviewer} onChange={(e) => setReviewer(e.target.value)} />
                </label>
                <label>
                  Return reason
                  <input value={reason} onChange={(e) => setReason(e.target.value)} />
                </label>
                {reviewMessage && <p role="status">{reviewMessage}</p>}
                {history.map((r) => (
                  <details key={r.number}>
                    <summary>
                      Revision {r.number}: {r.summary}
                    </summary>
                    <pre>{r.source}</pre>
                    <button
                      type="button"
                      disabled={busy || disabled}
                      onClick={() =>
                        void run(async () => {
                          const changes = await invoke<{ line: number; before: string | null; after: string | null }[]>('compare_revision', {
                            before: r.source,
                            after: buffer,
                          });
                          setComparison({ number: r.number, buffer, changes });
                        })
                      }
                    >
                      Show changed lines
                    </button>
                    {comparison?.number === r.number && comparison.buffer === buffer && (
                      <div>
                        <p>{comparison.changes.length} changed line positions</p>
                        {comparison.changes.map((change, index) => (
                          <div key={index}>
                            <strong>Line {change.line}</strong>
                            {change.before !== null && <pre style={{ whiteSpace: 'pre-wrap' }}>Removed: {change.before}</pre>}
                            {change.after !== null && <pre style={{ whiteSpace: 'pre-wrap' }}>Added: {change.after}</pre>}
                          </div>
                        ))}
                      </div>
                    )}
                    <details>
                      <summary>Compare with working buffer (side by side)</summary>
                      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 12 }}>
                        <div>
                          Checkpoint
                          <pre style={{ whiteSpace: 'pre-wrap' }}>{r.source}</pre>
                        </div>
                        <div>
                          Working buffer
                          <pre style={{ whiteSpace: 'pre-wrap' }}>{buffer}</pre>
                        </div>
                      </div>
                    </details>
                    <button
                      type="button"
                      disabled={busy || disabled || !reason.trim()}
                      onClick={() =>
                        void run(async () => {
                          if (!activeEntry?.id) return;
                          await invoke('return_to_draft', { id: activeEntry.id, number: r.number, reason });
                          setReviewMessage(activeEntry.id + ' revision ' + r.number + ': returned for changes');
                        })
                      }
                    >
                      Return for changes
                    </button>
                    <button
                      type="button"
                      disabled={busy || disabled || !reviewer.trim()}
                      onClick={() =>
                        void run(async () => {
                          if (!activeEntry?.id) return;
                          await invoke('request_review', { id: activeEntry.id, number: r.number, reviewer });
                          setReviewMessage('Review requested for ' + activeEntry.id + ' revision ' + r.number + '; not approved.');
                        })
                      }
                    >
                      Request review
                    </button>
                    <button
                      type="button"
                      disabled={busy || disabled}
                      onClick={() =>
                        void run(async () => {
                          if (!activeEntry?.id) return;
                          const request = await invoke<{ reviewer: string } | null>('review_request', { id: activeEntry.id, number: r.number });
                          const returned = await invoke<boolean>('returned', { id: activeEntry.id, number: r.number });
                          setReviewMessage(
                            activeEntry.id +
                              ' revision ' +
                              r.number +
                              ': ' +
                              (returned ? 'Returned for changes' : request ? 'In review — ' + request.reviewer : 'No review request'),
                          );
                        })
                      }
                    >
                      Check review status
                    </button>
                    <button
                      type="button"
                      className="btn-danger"
                      disabled={busy || disabled || dirty}
                      onClick={() =>
                        void run(async () => {
                          if (!window.confirm('Restore this checkpoint to the working draft? Previous working bytes will be retained in recovery.')) return;
                          const saved = await invoke<Snapshot>('restore_checkpoint', { path: active.path, expected: active.hash, number: r.number });
                          setActive({ path: active.path, hash: saved.hash });
                          onRead(saved.text);
                          await refresh();
                        })
                      }
                    >
                      Restore to working draft
                    </button>
                  </details>
                ))}
              </section>
        )}
        {alert}
      </section>
    );
  }

  if (view === 'reviews') {
    return (
      <section className="view-reviews" aria-label="Reviews">
        <p className="helper-text">Working-document review dates are draft metadata, not approved revision status.</p>
        <div className="cta-row">
          <button
            type="button"
            className="btn-primary"
            disabled={busy || disabled}
            onClick={() =>
              void run(async () => {
                const now = new Date();
                const today = [now.getFullYear(), String(now.getMonth() + 1).padStart(2, '0'), String(now.getDate()).padStart(2, '0')].join('-');
                setDashboard(await invoke('review_dashboard', { today }));
              })
            }
          >
            Refresh draft review dashboard
          </button>
          <button
            type="button"
            className="btn-secondary"
            disabled={busy || disabled}
            onClick={() =>
              void run(async () => {
                setRegister(await invoke<string>('document_register'));
              })
            }
          >
            Generate private CSV register
          </button>
        </div>
        {dashboard !== null && (
          <table className="library-table">
            <thead>
              <tr>
                <th scope="col">Document</th>
                <th scope="col">Review date</th>
                <th scope="col">Status</th>
              </tr>
            </thead>
            <tbody>
              {dashboard.map((row) => (
                <tr key={row.path}>
                  <td>{row.title}</td>
                  <td>{row.review_date ?? 'Not recorded'}</td>
                  <td>
                    <span className={'chip chip-' + (row.status.includes('overdue') ? 'accent' : row.status.includes('due') ? 'warn' : 'ok')}>
                      {row.status.replaceAll('_', ' ')}
                    </span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        {dashboard !== null && dashboard.length === 0 && <p className="empty-state">No documents.</p>}
        {register && (
          <details>
            <summary>Register preview (private)</summary>
            <textarea readOnly value={register} rows={8} />
            <button
              type="button"
              onClick={() => {
                const url = URL.createObjectURL(new Blob([register], { type: 'text/csv;charset=utf-8' }));
                const a = document.createElement('a');
                a.href = url;
                a.download = 'policyloop-register.csv';
                a.click();
                window.setTimeout(() => URL.revokeObjectURL(url), 1000);
              }}
            >
              Download CSV
            </button>
          </details>
        )}
        <GovernancePanel key={'reviews:' + name} active={null} id={null} dirty={false} disabled={busy || disabled} run={run} reviewsOnly />
        {alert}
      </section>
    );
  }

  if (view === 'publish') {
    return (
      <section className="view-publish" aria-label="Publish">
        <p className="helper-text">
          Staff output: <strong>{output || 'Not set'}</strong>. Approval does not publish. Drafts never appear here.
        </p>
        <PublicationPanel key={name} disabled={busy || disabled || dirty} run={run} />
        {alert}
      </section>
    );
  }

  if (view === 'brand') {
    return (
      <section className="view-brand" aria-label="Brand and templates">
        <ConfigurationPanel key={name + ':' + (active?.path ?? '')} active={active} dirty={dirty} disabled={busy || disabled} run={run} refresh={refresh} />
        {alert}
      </section>
    );
  }

  if (view === 'workspace') {
    return (
      <section className="view-workspace" aria-label="Workspace">
        <p className="helper-text">
          Private source and staff output stay separate. Files remain on this PC.
        </p>
        <dl className="workspace-facts">
          <div>
            <dt>Workspace</dt>
            <dd>{name}</dd>
          </div>
          <div>
            <dt>Private source</dt>
            <dd>{source}</dd>
          </div>
          <div>
            <dt>Staff output</dt>
            <dd>{output}</dd>
          </div>
        </dl>
        <button
          type="button"
          className="btn-secondary"
          disabled={busy || disabled}
          onClick={() =>
            void run(async () => {
              if (dirty && !window.confirm('Close workspace with unsaved editor changes?')) return;
              await invoke('close_workspace');
              clearWorkspaceLocal();
            })
          }
        >
          Close workspace
        </button>
        <CollectionPanel
          disabled={busy || disabled}
          onDraft={(text) => {
            if (dirty && !window.confirm('Discard unsaved editor changes?')) return;
            setActive(null);
            setHistory([]);
            setComparison(null);
            onRead(text);
            onNavigate('document');
          }}
        />
        {alert}
      </section>
    );
  }

  // tools
  return (
    <section className="view-tools" aria-label="Tools">
      <ImportPanel key={name} disabled={busy || disabled} dirty={dirty} run={run} refresh={refresh} />
      <OperationsPanel key={name || 'closed'} open={!!name} disabled={busy || disabled} run={run} />
      <details className="advanced-tools">
        <summary>Advanced recovery and movement</summary>
        <button
          type="button"
          disabled={busy || disabled}
          onClick={() =>
            void run(async () => {
              setReports(await invoke('inspect_recovery'));
            })
          }
        >
          Inspect recovery records
        </button>
        {reports.length > 0 && (
          <ul>
            {reports.map((r) => (
              <li key={r.record}>
                {r.path}: {r.status}{' '}
                {r.status === 'ReplacementPresent' && r.replacement_hash && (
                  <button
                    type="button"
                    disabled={busy || disabled || dirty}
                    onClick={() =>
                      void run(async () => {
                        if (!window.confirm('Restore the original document from this recovery record? Current saved bytes will be retained in a new recovery record.'))
                          return;
                        const saved = await invoke<Snapshot>('restore_recovery', { record: r.record, expected: r.replacement_hash });
                        if (active?.path === r.path) {
                          setActive({ path: r.path, hash: saved.hash });
                          onRead(saved.text);
                          setHistory([]);
                          setComparison(null);
                        }
                        setReports(await invoke('inspect_recovery'));
                        await refresh();
                      })
                    }
                  >
                    Restore original
                  </button>
                )}
              </li>
            ))}
          </ul>
        )}
        <label>
          Rename or move document (existing directory)
          <input
            value={renamePath}
            onChange={(e) => {
              setRenamePath(e.target.value);
              setMoveReport('');
            }}
          />
        </label>
        <button
          type="button"
          disabled={busy || disabled || dirty || !active || !renamePath.trim()}
          onClick={() =>
            void run(async () => {
              if (active) setMoveReport(JSON.stringify(await invoke('move_preflight', { from: active.path, to: renamePath, expected: active.hash }), null, 2));
            })
          }
        >
          Inspect move preflight
        </button>
        <button
          type="button"
          disabled={busy || disabled || dirty || !active || !renamePath.trim()}
          onClick={() =>
            void run(async () => {
              if (active) setMoveReport(JSON.stringify(await invoke('linked_move_plan', { from: active.path, to: renamePath, expected: active.hash }), null, 2));
            })
          }
        >
          Preview linked move rewrites (read only)
        </button>
        <button
          type="button"
          disabled={busy || disabled || dirty || !active || !renamePath.trim()}
          onClick={() =>
            void run(async () => {
              if (!active) return;
              const args = { from: active.path, to: renamePath, expected: active.hash };
              const [plan, digest] = await invoke<[{ blockers: string[] }, string]>('linked_move_preview', args);
              setMoveReport(JSON.stringify(plan, null, 2));
              if (plan.blockers.length) return;
              if (!window.confirm('Reserve this linked migration? No working documents will change until execution.')) return;
              const id = crypto.randomUUID();
              setMoveId(id);
              await invoke('reserve_linked_move', { id, ...args, previewDigest: digest });
            })
          }
        >
          Reserve linked migration
        </button>
        <button
          type="button"
          disabled={busy || disabled || dirty || !active || !moveId || !renamePath.trim()}
          onClick={() =>
            void run(async () => {
              if (!window.confirm('Execute reserved migration? Interrupted changes require journal inspection.')) return;
              const saved = await invoke<Snapshot>('execute_linked_move', { id: moveId });
              setActive(null);
              onRead(saved.text);
              setRenamePath('');
              setHistory([]);
              setComparison(null);
              await refresh();
            })
          }
        >
          Execute reserved migration
        </button>
        <button
          type="button"
          disabled={busy || disabled || !moveId}
          onClick={() => void run(async () => setMoveReport(JSON.stringify(await invoke('inspect_linked_move', { id: moveId }), null, 2)))}
        >
          Inspect linked migration journal
        </button>
        <button
          type="button"
          disabled={busy || disabled || !moveId}
          onClick={() =>
            void run(async () =>
              setMoveReport(
                JSON.stringify({ progress: await invoke('migration_progress', { id: moveId }), states: await invoke('inspect_linked_move', { id: moveId }) }, null, 2),
              ),
            )
          }
        >
          Inspect migration progress and current states
        </button>
        <button
          type="button"
          disabled={busy || disabled || dirty || !moveId}
          onClick={() =>
            void run(async () => {
              if (!window.confirm('Acknowledge reconciled migration? Journals and documents will be retained.')) return;
              await invoke('acknowledge_migration', { id: moveId });
              setMoveReport(JSON.stringify(await invoke('migration_progress', { id: moveId }), null, 2));
            })
          }
        >
          Acknowledge reconciled migration
        </button>
        <button type="button" disabled={busy || disabled} onClick={() => void run(async () => setMoveReport(JSON.stringify(await invoke('list_linked_migrations'), null, 2)))}>
          List linked migration journals
        </button>
        <button
          type="button"
          disabled={busy || disabled || dirty || !moveId}
          onClick={() =>
            void run(async () => {
              if (!window.confirm('Retry an untouched reserved migration?')) return;
              await invoke('resume_linked_move', { id: moveId });
              setActive(null);
              setHistory([]);
              setComparison(null);
              await refresh();
              setMoveReport(JSON.stringify(await invoke('inspect_linked_move', { id: moveId }), null, 2));
            })
          }
        >
          Retry untouched migration
        </button>
        <button
          type="button"
          disabled={busy || disabled || dirty || !moveId}
          onClick={() =>
            void run(async () => {
              if (!window.confirm('Restore captured original documents? The destination will be retained for manual reconciliation.')) return;
              await invoke('rollback_linked_move', { id: moveId });
              setActive(null);
              setHistory([]);
              setComparison(null);
              await refresh();
              setMoveReport(JSON.stringify(await invoke('inspect_linked_move', { id: moveId }), null, 2));
            })
          }
        >
          Restore migration originals
        </button>
        <button
          type="button"
          disabled={busy || disabled || dirty || !active || !renamePath.trim()}
          onClick={() =>
            void run(async () => {
              if (!active || !window.confirm('Rename the saved document? Existing destination files will not be overwritten.')) return;
              const preflight = await invoke<{ blockers: string[] }>('move_preflight', { from: active.path, to: renamePath, expected: active.hash });
              if (preflight.blockers.length) {
                setMoveReport(JSON.stringify(preflight, null, 2));
                return;
              }
              const id = crypto.randomUUID();
              setMoveId(id);
              setMoveReport('');
              const saved = await invoke<Snapshot>('move_unlinked_document', { id, from: active.path, to: renamePath, expected: active.hash });
              setActive({ path: renamePath, hash: saved.hash });
              setAssetReference('');
              setRenamePath('');
              setHistory([]);
              setComparison(null);
              setReports([]);
              setDashboard(null);
              setRegister('');
              await refresh();
            })
          }
        >
          Rename or move saved document
        </button>
        <button
          type="button"
          disabled={busy || disabled || dirty || !active || !renamePath.trim()}
          onClick={() =>
            void run(async () => {
              if (!active || !window.confirm('Complete an interrupted same-directory rename? Both paths must still hold identical expected bytes.')) return;
              const saved = await invoke<Snapshot>('resume_rename_document', { from: active.path, to: renamePath, expected: active.hash });
              setActive({ path: renamePath, hash: saved.hash });
              setAssetReference('');
              setRenamePath('');
              setHistory([]);
              setComparison(null);
              setReports([]);
              setDashboard(null);
              setRegister('');
              await refresh();
            })
          }
        >
          Resume interrupted rename
        </button>
        <label>
          Move transaction ID
          <input
            value={moveId}
            onChange={(e) => {
              setMoveId(e.target.value);
              setMoveReport('');
            }}
          />
        </label>
        <button type="button" disabled={busy || disabled || !moveId} onClick={() => void run(async () => setMoveReport(JSON.stringify(await invoke('inspect_move', { id: moveId }), null, 2)))}>
          Inspect move recovery
        </button>
        {moveReport && <pre>{moveReport}</pre>}
        <button type="button" disabled={busy || disabled} onClick={() => void run(async () => setMoves(await invoke('list_move_records')))}>
          List move records
        </button>
        {moves.map(([id, record, status]) => (
          <div key={id}>
            {record.from} → {record.to}: {status}
            <button
              type="button"
              disabled={busy || disabled || dirty || status !== 'SourceOnly'}
              onClick={() =>
                void run(async () => {
                  if (!window.confirm('Retry this move without overwriting the destination?')) return;
                  const saved = await invoke<Snapshot>('retry_move', { id });
                  if (active?.path === record.from) {
                    setActive({ path: record.to, hash: saved.hash });
                    onRead(saved.text);
                  }
                  setMoves(await invoke('list_move_records'));
                  await refresh();
                })
              }
            >
              Retry move
            </button>
          </div>
        ))}
      </details>
      {alert}
    </section>
  );
}
