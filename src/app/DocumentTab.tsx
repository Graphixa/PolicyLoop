import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { joinSource, splitSource } from '../format';
import { assertVisualEntry } from '../roundtrip';
import { metadataFields, updateMetadata } from '../metadata';
import { appendSourceBlock, replaceComponentReference, replaceUniqueSourceBlock } from '../sourceInsert';
import { SourceInsertPanel } from '../SourceInsertPanel';
import { ApprovalActions } from './ApprovalActions';
import { useApi } from './api';
import { ImportAssetDialog } from './ImportAssetDialog';
import { dateLabel, formatDate, isReadOnly, primaryActionFor, versionLine } from './labels';
import { PropertiesInspector } from './PropertiesInspector';
import { PublishDialog } from './PublishDialog';
import { Banner, Dialog, StateChip, message } from './ui';
import { VisualEditor, type VisualHandle, type VisualResult } from './VisualEditor';
import type { Change, DocumentSummary, PublishResult, Revision, Snapshot } from './types';

type SaveStatus = 'saved' | 'saving' | 'unsaved' | 'error';
type InspectorTab = 'properties' | 'outline' | 'history' | 'approval';
const inspectorOrder: InspectorTab[] = ['properties', 'outline', 'history', 'approval'];

const same = (a: number[], b: number[]) => a.length === b.length && a.every((v, i) => v === b[i]);
/**
 * Split frontmatter from body. Blank lines between them belong to the frontmatter side so the body
 * starts at its first line of content; joining the parts always reproduces the original bytes.
 */
const safeSplit = (source: string) => {
  let parts: { frontmatter: string; body: string };
  try {
    parts = splitSource(source);
  } catch {
    return { frontmatter: '', body: source };
  }
  const lead = /^(?:[ \t]*\r?\n)+/.exec(parts.body)?.[0] ?? '';
  return { frontmatter: parts.frontmatter + lead, body: parts.body.slice(lead.length) };
};
const safeFields = (source: string): Record<string, string> => {
  try {
    return Object.fromEntries(metadataFields(source));
  } catch {
    return {};
  }
};

type CompareState = {
  title: string;
  beforeLabel: string;
  afterLabel: string;
  changes: Change[];
};

type DocumentTabProps = {
  path: string;
  tabId?: string;
  panelId?: string;
  summary: DocumentSummary | undefined;
  visible: boolean;
  today: string;
  actor: string;
  collectionName: (id: string | null) => string;
  autosaveMs?: number;
  pollMs?: number;
  onChanged: () => void;
  onMeta: (meta: { title: string; dirty: boolean }) => void;
  onPublished: (result: PublishResult, title: string) => void;
  onMove?: (from: string, title: string, expected: number[]) => void;
};

export function DocumentTab({ path, tabId, panelId, summary, visible, today, actor, collectionName, autosaveMs = 1200, pollMs = 4000, ...parent }: DocumentTabProps) {
  const api = useApi();
  // Callbacks from the parent change identity on every render; keep them out of effect dependencies.
  const callbacks = useRef(parent);
  callbacks.current = parent;
  const onChanged = useCallback(() => callbacks.current.onChanged(), []);
  const [loaded, setLoaded] = useState(false);
  const [loadError, setLoadError] = useState('');
  const [source, setSourceState] = useState('');
  const sourceRef = useRef('');
  const savedRef = useRef('');
  const hashRef = useRef<number[]>([]);
  const visualRef = useRef<VisualHandle>(null);
  const [saveStatus, setSaveStatus] = useState<SaveStatus>('saved');
  const [saveError, setSaveError] = useState('');
  const [mode, setMode] = useState<'visual' | 'source'>('source');
  const [visualKey, setVisualKey] = useState(0);
  const [visualError, setVisualError] = useState('');
  const [modeNotice, setModeNotice] = useState('');
  const [unlocked, setUnlocked] = useState(false);
  const [conflict, setConflict] = useState<Snapshot | null>(null);
  const [comparison, setComparison] = useState<CompareState | null>(null);
  const [adopted, setAdopted] = useState('');
  const [busy, setBusy] = useState('');
  const [actionError, setActionError] = useState('');
  const [publishing, setPublishing] = useState(false);
  const [returning, setReturning] = useState(false);
  const [importingAsset, setImportingAsset] = useState(false);
  const [inspector, setInspector] = useState<InspectorTab>('properties');
  const [revisions, setRevisions] = useState<Revision[]>([]);
  const root = useRef<HTMLDivElement>(null);

  const state = summary?.state ?? 'draft';
  const readOnly = isReadOnly(state) && !(state === 'published' && unlocked);
  const [pendingVisual, setPendingVisual] = useState(false);
  const dirty = source !== savedRef.current || !!visualError || pendingVisual;
  const fields = useMemo(() => safeFields(source), [source]);
  const body = safeSplit(source).body;
  const title = fields.title || summary?.title || path;

  const setSource = useCallback((next: string) => {
    sourceRef.current = next;
    setSourceState(next);
    setSaveStatus((s) => (s === 'saving' ? s : 'unsaved'));
  }, []);

  /** Adopt text that is now on disk (initial read, external update or restore). */
  const adopt = useCallback((snapshot: Snapshot, initial = false) => {
    sourceRef.current = snapshot.text;
    savedRef.current = snapshot.text;
    hashRef.current = snapshot.hash;
    setSourceState(snapshot.text);
    setSaveStatus('saved');
    setSaveError('');
    setVisualError('');
    setConflict(null);
    setVisualKey((k) => k + 1);
    // Visual editing is only offered when the body round-trips without loss; otherwise use Source.
    try {
      assertVisualEntry(safeSplit(snapshot.text).body);
      if (initial) setMode('visual');
    } catch {
      setMode('source');
      setModeNotice('This document uses formatting the visual editor cannot edit safely yet, so it is shown in Source view. Nothing is lost.');
    }
  }, []);

  // Initial load.
  useEffect(() => {
    let alive = true;
    api.readDocument(path).then(
      (snapshot) => {
        if (!alive) return;
        adopt(snapshot, true);
        setLoaded(true);
      },
      (e) => alive && setLoadError(message(e)),
    );
    return () => {
      alive = false;
    };
  }, [api, path, adopt]);

  useEffect(() => {
    callbacks.current.onMeta({ title, dirty });
  }, [title, dirty]);

  useEffect(() => {
    if (state === 'draft') setUnlocked(false);
  }, [state]);

  useEffect(() => {
    if (summary?.id) void api.revisions(summary.id).then(setRevisions, () => setRevisions([]));
  }, [api, summary?.id, summary?.checkpoint, summary?.last_edited_unix]);

  const applyVisual = useCallback(
    (r: VisualResult) => {
      setPendingVisual(false);
      if (!r.ok) {
        setVisualError(r.error);
        return;
      }
      setVisualError('');
      const parts = safeSplit(sourceRef.current);
      const next = joinSource({ ...parts, body: r.body });
      if (next !== sourceRef.current) setSource(next);
      else if (next === savedRef.current) setSaveStatus((s) => (s === 'unsaved' ? 'saved' : s));
    },
    [setSource],
  );

  /** Write the current text to disk. Returns the hash to use for the next operation, or null if not saved. */
  const save = useCallback(async (): Promise<number[] | null> => {
    const flushed = visualRef.current?.flush();
    let text = sourceRef.current;
    if (flushed) {
      if (!flushed.ok) {
        setVisualError(flushed.error);
        return null;
      }
      text = joinSource({ ...safeSplit(text), body: flushed.body });
      sourceRef.current = text;
      setSourceState(text);
    }
    if (text === savedRef.current) return hashRef.current;
    setSaveStatus('saving');
    try {
      const snapshot = await api.saveDocument(path, hashRef.current, text);
      savedRef.current = snapshot.text;
      hashRef.current = snapshot.hash;
      setSaveStatus(sourceRef.current === snapshot.text ? 'saved' : 'unsaved');
      setSaveError('');
      onChanged();
      return snapshot.hash;
    } catch (e) {
      const text = message(e);
      if (/changed externally/i.test(text)) {
        try {
          setConflict(await api.readDocument(path));
          setSaveStatus('unsaved');
          return null;
        } catch (inner) {
          setSaveError(message(inner));
        }
      } else setSaveError(text);
      setSaveStatus('error');
      return null;
    }
  }, [api, path, onChanged]);

  // Autosave drafts shortly after the last change.
  useEffect(() => {
    if (!loaded || readOnly || conflict || visualError || saveStatus === 'saving' || source === savedRef.current) return;
    if (saveStatus === 'error') return;
    const timer = window.setTimeout(() => void save(), autosaveMs);
    return () => window.clearTimeout(timer);
  }, [loaded, readOnly, conflict, visualError, saveStatus, source, save, autosaveMs]);

  // Notice edits made by another program (or recovery), immediately on becoming visible, on focus and periodically.
  useEffect(() => {
    if (!loaded || !visible) return;
    let running = false;
    const check = async () => {
      if (running || saveStatus === 'saving') return;
      running = true;
      try {
        const disk = await api.readDocument(path);
        if (same(disk.hash, hashRef.current)) return;
        if (sourceRef.current === savedRef.current && !visualRef.current?.flush()) {
          adopt(disk);
          setAdopted('This document was changed outside PolicyLoop. You are looking at the latest version.');
          onChanged();
        } else setConflict((c) => (c && same(c.hash, disk.hash) ? c : disk));
      } catch {
        /* a transient read failure is not a conflict */
      } finally {
        running = false;
      }
    };
    void check();
    const id = window.setInterval(() => void check(), pollMs);
    window.addEventListener('focus', check);
    return () => {
      window.clearInterval(id);
      window.removeEventListener('focus', check);
    };
  }, [api, path, loaded, visible, saveStatus, adopt, onChanged, pollMs]);

  async function run(label: string, action: (hash: number[]) => Promise<unknown>) {
    setActionError('');
    setBusy(label);
    try {
      const hash = await save();
      if (!hash) {
        if (!conflict) setActionError(visualError || saveError || 'Save the document first.');
        return;
      }
      await action(hash);
      onChanged();
    } catch (e) {
      setActionError(message(e));
    } finally {
      setBusy('');
    }
  }

  const primary = primaryActionFor[state];
  function doPrimary() {
    if (primary.action === 'send') void run('send', (h) => api.sendForApproval(path, h, actor));
    else if (primary.action === 'approve') void run('approve', (h) => api.approve(path, h, actor));
    else if (primary.action === 'publish') void run('publish', async () => setPublishing(true));
    else {
      setUnlocked(true);
      setAdopted('');
      setActionError('');
    }
  }

  async function requestMove() {
    setActionError('');
    const hash = await save();
    if (!hash) {
      if (!conflict) setActionError(visualError || saveError || 'Save the document first.');
      return;
    }
    callbacks.current.onMove?.(path, title, hash);
  }

  async function previewDraftPdf() {
    setActionError('');
    setBusy('pdf');
    try {
      if (!readOnly) {
        const hash = await save();
        if (!hash) {
          if (!conflict) setActionError(visualError || saveError || 'Save the document first.');
          return;
        }
      }
      const status = await api.typstStatus();
      if (!status.path) {
        setActionError(status.reason ?? 'Typst 0.13.1 is not available on this computer. Check Settings → General → Publishing.');
        return;
      }
      const themes = await api.listThemes();
      const theme = 'default' in themes ? 'default' : (Object.keys(themes)[0] ?? 'default');
      const bytes = await api.draftPdf(path, theme, status.path);
      const previewPath = await api.saveDraftPdf(path, bytes);
      await api.openInShell(previewPath, true);
      setAdopted(`Draft PDF preview saved to ${previewPath} (outside the staff folder) and revealed in your file manager.`);
    } catch (e) {
      setActionError(message(e));
    } finally {
      setBusy('');
    }
  }

  function openImportImage() {
    if (readOnly) return;
    const flushed = visualRef.current?.flush();
    if (flushed) {
      if (!flushed.ok) {
        setVisualError(flushed.error);
        return;
      }
      applyVisual(flushed);
    }
    setImportingAsset(true);
  }

  async function switchMode(next: 'visual' | 'source') {
    if (next === mode) return;
    if (next === 'source') {
      const r = visualRef.current?.flush();
      if (r && !r.ok && !window.confirm('The last visual change cannot be kept. Switch to Source without it?')) return;
      if (r?.ok) applyVisual(r);
      setVisualError('');
      setModeNotice('');
      setMode('source');
      return;
    }
    try {
      assertVisualEntry(safeSplit(sourceRef.current).body);
    } catch (e) {
      setModeNotice(message(e));
      return;
    }
    setModeNotice('');
    setVisualKey((k) => k + 1);
    setMode('visual');
  }

  function changeField(field: string, value: string) {
    try {
      const next = updateMetadata(sourceRef.current, field, value);
      if (next !== sourceRef.current) setSource(next);
      setActionError('');
    } catch (e) {
      setActionError(message(e));
    }
  }

  const keyHandler = (e: KeyboardEvent) => {
    if (!(e.ctrlKey || e.metaKey)) return;
    if (e.key.toLowerCase() === 's') {
      e.preventDefault();
      void save();
    } else if (e.key.toLowerCase() === 'p' && state === 'approved') {
      e.preventDefault();
      doPrimary();
    }
  };

  const moveInspector = (e: KeyboardEvent, current: InspectorTab) => {
    const i = inspectorOrder.indexOf(current);
    let next = -1;
    if (e.key === 'ArrowRight') next = (i + 1) % inspectorOrder.length;
    else if (e.key === 'ArrowLeft') next = (i - 1 + inspectorOrder.length) % inspectorOrder.length;
    else if (e.key === 'Home') next = 0;
    else if (e.key === 'End') next = inspectorOrder.length - 1;
    if (next < 0) return;
    e.preventDefault();
    const target = inspectorOrder[next];
    setInspector(target);
    requestAnimationFrame(() => document.getElementById(`tab-${target}-${path}`)?.focus());
  };

  const outline = useMemo(
    () =>
      body
        .split(/\r?\n/)
        .map((line) => /^(#{1,6}) +(.+?)\s*$/.exec(line))
        .filter((m): m is RegExpExecArray => !!m)
        .map((m) => ({ level: m[1].length, text: m[2] })),
    [body],
  );
  const words = body.trim() ? body.trim().split(/\s+/).length : 0;

  const panelAttrs = panelId
    ? { id: panelId, role: 'tabpanel' as const, 'aria-labelledby': tabId }
    : {};

  if (loadError)
    return (
      <div className="pl-doc" hidden={!visible} {...panelAttrs}>
        <Banner tone="danger">This document could not be opened. {loadError}</Banner>
      </div>
    );
  if (!loaded) return <div className="pl-doc" hidden={!visible} aria-busy="true" {...panelAttrs} />;

  const lockText: Record<string, string> = {
    awaiting_approval: 'Awaiting approval. Editing is locked so that what you approve is exactly what gets published.',
    approved: `Approved and ready to publish as v${summary?.next_version ?? 1}. Editing is locked.`,
    published: `v${summary?.live_version ?? ''} is live. To change it, create a new draft; staff keep seeing v${summary?.live_version ?? ''} until you publish again.`,
  };

  return (
    <div className="pl-doc" hidden={!visible} ref={root} onKeyDown={keyHandler} {...panelAttrs}>
      <header className="pl-doc-head">
        <div className="pl-doc-title">
          <input
            key={`title-${fields.title ?? ''}`}
            className="pl-title-input"
            aria-label="Document title"
            defaultValue={fields.title ?? ''}
            readOnly={readOnly}
            onBlur={(e) => e.target.value !== (fields.title ?? '') && e.target.value.trim() && changeField('title', e.target.value.trim())}
            onKeyDown={(e) => e.key === 'Enter' && (e.target as HTMLInputElement).blur()}
          />
          <div className="pl-doc-meta">
            <StateChip state={state} />
            <span>{summary ? versionLine(summary) : ''}</span>
            {fields.collection && <span>{collectionName(fields.collection)}</span>}
            {fields.review_date && <span>Review {formatDate(fields.review_date)}</span>}
          </div>
        </div>
        <div className="pl-doc-actions">
          <button type="button" className="pl-btn" disabled={!!busy || !!conflict || !!visualError || !loaded} onClick={() => void previewDraftPdf()}>
            {busy === 'pdf' ? 'Creating PDF…' : 'Preview as PDF'}
          </button>
          {callbacks.current.onMove && (
            <button type="button" className="pl-btn" disabled={!!busy || !!conflict || !!visualError || !loaded} onClick={() => void requestMove()}>
              Move / Rename
            </button>
          )}
          {(state === 'awaiting_approval' || state === 'approved') && (
            <button type="button" className="pl-btn" disabled={!!busy} onClick={() => setReturning(true)}>
              Return to draft
            </button>
          )}
          {!(state === 'published' && unlocked) && (
            <button type="button" className="pl-btn pl-btn-primary" disabled={!!busy || !!conflict} onClick={doPrimary}>
              {busy ? 'Working…' : primary.label}
            </button>
          )}
        </div>
      </header>

      {adopted && (
        <Banner tone="info" actions={<button type="button" className="pl-btn pl-btn-small" onClick={() => setAdopted('')}>Dismiss</button>}>
          {adopted}
        </Banner>
      )}
      {actionError && <Banner tone="danger">{actionError}</Banner>}
      {conflict && (
        <Banner
          tone="warn"
          actions={
            <>
              <button
                type="button"
                className="pl-btn pl-btn-small pl-btn-primary"
                onClick={() => {
                  hashRef.current = conflict.hash;
                  setConflict(null);
                  setAdopted('Your version replaced the one saved elsewhere. The other version is kept in your recovery files.');
                  void save();
                }}
              >
                Keep my changes
              </button>
              <button
                type="button"
                className="pl-btn pl-btn-small"
                onClick={() => {
                  if (source !== savedRef.current && !window.confirm('Discard your unsaved changes and use the version on disk?')) return;
                  adopt(conflict);
                  onChanged();
                }}
              >
                Use the version on disk
              </button>
              <button
                type="button"
                className="pl-btn pl-btn-small"
                onClick={() =>
                  void api.compare(conflict.text, sourceRef.current).then(
                    (changes) => setComparison({ title: 'Compare versions', beforeLabel: 'On disk', afterLabel: 'Yours', changes }),
                    (e) => setActionError(message(e)),
                  )
                }
              >
                Compare
              </button>
            </>
          }
        >
          <strong>This document was changed outside PolicyLoop while you were editing.</strong> Choose which version to keep.
        </Banner>
      )}
      {readOnly && lockText[state] && <Banner tone="info">{lockText[state]}</Banner>}
      {state === 'published' && unlocked && (
        <Banner tone="info">You are editing a new draft. Staff keep seeing v{summary?.live_version} until you approve and publish your changes.</Banner>
      )}
      {modeNotice && <Banner tone="info">{modeNotice}</Banner>}
      {visualError && (
        <Banner tone="warn">
          The last change cannot be kept in the visual editor and is not saved. {visualError} Undo it, or switch to Source view.
        </Banner>
      )}

      <div className="pl-doc-body">
        <section className="pl-editor" aria-label="Document editor">
          <div className="pl-modebar">
            <div className="pl-segment" role="group" aria-label="Editing view">
              <button type="button" aria-pressed={mode === 'visual'} onClick={() => void switchMode('visual')}>
                Visual
              </button>
              <button type="button" aria-pressed={mode === 'source'} onClick={() => void switchMode('source')}>
                Source
              </button>
            </div>
          </div>
          {mode === 'visual' ? (
            <div className="pl-canvas">
              <VisualEditor
                key={`${visualKey}`}
                ref={visualRef}
                body={body}
                readOnly={readOnly}
                onEdit={() => {
                  setPendingVisual(true);
                  setSaveStatus((s) => (s === 'saving' ? s : 'unsaved'));
                }}
                onResult={applyVisual}
                onInsertImage={!readOnly ? openImportImage : undefined}
              />
            </div>
          ) : (
            <div className="pl-source">
              <label className="pl-sr-only" htmlFor={`src-${path}`}>
                Markdown source
              </label>
              <textarea id={`src-${path}`} className="pl-source-area" spellCheck={false} readOnly={readOnly} value={source} onChange={(e) => setSource(e.target.value)} />
              {!readOnly && (
                <div className="pl-source-tools">
                  <div style={{ marginBottom: 'var(--space-2)' }}>
                    <button type="button" className="pl-btn pl-btn-small" onClick={() => setImportingAsset(true)}>
                      Import image…
                    </button>
                  </div>
                  <SourceInsertPanel
                    disabled={false}
                    source={source}
                    onInsert={(text) => setSource(joinSource({ ...safeSplit(sourceRef.current), body: appendSourceBlock(safeSplit(sourceRef.current).body, text) }))}
                    onReplaceBlock={(a, b) => setSource(joinSource({ ...safeSplit(sourceRef.current), body: replaceUniqueSourceBlock(safeSplit(sourceRef.current).body, a, b) }))}
                    onReplace={(a, b) => setSource(joinSource({ ...safeSplit(sourceRef.current), body: replaceComponentReference(safeSplit(sourceRef.current).body, a, b) }))}
                  />
                </div>
              )}
            </div>
          )}
        </section>

        <aside className="pl-inspector" aria-label="Document details">
          <div className="pl-inspector-tabs" role="tablist" aria-label="Details">
            {inspectorOrder.map((t) => (
              <button
                key={t}
                type="button"
                role="tab"
                id={`tab-${t}-${path}`}
                aria-selected={inspector === t}
                aria-controls={`panel-${path}`}
                tabIndex={inspector === t ? 0 : -1}
                onClick={() => setInspector(t)}
                onKeyDown={(e) => moveInspector(e, t)}
              >
                {t[0].toUpperCase() + t.slice(1)}
              </button>
            ))}
          </div>
          <div role="tabpanel" id={`panel-${path}`} aria-labelledby={`tab-${inspector}-${path}`} className="pl-inspector-panel">
            {inspector === 'properties' && (
              <PropertiesInspector
                path={path}
                source={source}
                fields={fields}
                summary={summary}
                today={today}
                state={state}
                readOnly={readOnly}
                dirty={dirty}
                collectionName={collectionName}
                onChangeField={changeField}
                onSaveFirst={save}
              />
            )}
            {inspector === 'outline' &&
              (outline.length === 0 ? (
                <p className="pl-muted">Headings you add will appear here.</p>
              ) : (
                <ol className="pl-outline">
                  {outline.map((h, i) => (
                    <li key={i} style={{ paddingInlineStart: `${(h.level - 1) * 12}px` }}>
                      <button
                        type="button"
                        className="pl-link"
                        onClick={() => {
                          const el = Array.from(root.current?.querySelectorAll<HTMLElement>('.pl-prose h1, .pl-prose h2, .pl-prose h3, .pl-prose h4') ?? []).find((n) => n.textContent === h.text);
                          el?.scrollIntoView?.({ block: 'center' });
                        }}
                      >
                        {h.text}
                      </button>
                    </li>
                  ))}
                </ol>
              ))}
            {inspector === 'history' && (
              <>
                <button
                  type="button"
                  className="pl-btn pl-btn-small"
                  disabled={!!busy || readOnly}
                  onClick={() =>
                    void run('restore-point', async (h) => {
                      const created = await api.checkpoint(path, h, 'Restore point saved by administrator');
                      if (summary?.id) setRevisions(await api.revisions(summary.id));
                      else setRevisions((prev) => [...prev, created]);
                    })
                  }
                >
                  Save restore point
                </button>
                {revisions.length === 0 ? (
                  <p className="pl-muted">Restore points are saved when you send a document for approval, or when you save one yourself.</p>
                ) : (
                  <ol className="pl-history">
                    {[...revisions].reverse().map((r) => (
                      <li key={r.number}>
                        <div>
                          <strong>Restore point {r.number}</strong>
                          <span>{r.summary}</span>
                        </div>
                        <div className="pl-history-actions">
                          <button
                            type="button"
                            className="pl-btn pl-btn-small"
                            disabled={!!busy}
                            onClick={() =>
                              void api.compare(r.source, sourceRef.current).then(
                                (changes) =>
                                  setComparison({
                                    title: `Compare with restore point ${r.number}`,
                                    beforeLabel: `Restore point ${r.number}`,
                                    afterLabel: 'Current text',
                                    changes,
                                  }),
                                (e) => setActionError(message(e)),
                              )
                            }
                          >
                            Compare
                          </button>
                          <button
                            type="button"
                            className="pl-btn pl-btn-small"
                            disabled={readOnly || !!busy}
                            onClick={() => {
                              if (!window.confirm(`Replace the current text with restore point ${r.number}? Your current text is kept in your recovery files.`)) return;
                              void run('restore', async (h) => adopt(await api.restoreCheckpoint(path, h, r.number)));
                            }}
                          >
                            Restore
                          </button>
                        </div>
                      </li>
                    ))}
                  </ol>
                )}
              </>
            )}
            {inspector === 'approval' && (
              <>
                <ul className="pl-approval">
                  <li className={state !== 'draft' ? 'is-done' : 'is-current'}>Draft{state === 'draft' ? ' — you are editing' : ''}</li>
                  <li className={state === 'awaiting_approval' ? 'is-current' : state === 'approved' || state === 'published' ? 'is-done' : ''}>Awaiting approval</li>
                  <li className={state === 'approved' ? 'is-current' : state === 'published' ? 'is-done' : ''}>Approved</li>
                  <li className={state === 'published' ? 'is-current' : ''}>
                    Published{summary?.live_version ? ` — v${summary.live_version} is live` : ''}
                  </li>
                </ul>
                <ApprovalActions
                  path={path}
                  docId={fields.id ?? summary?.id ?? null}
                  actor={actor}
                  checkpoint={summary?.checkpoint ?? null}
                  revisions={revisions}
                  dirty={dirty}
                  blocked={!!conflict || !!visualError}
                  onSaveFirst={save}
                  onChanged={onChanged}
                />
              </>
            )}
          </div>
        </aside>
      </div>

      <footer className="pl-statusbar">
        <span role="status" aria-live="polite" aria-atomic="true">
          {saveStatus === 'saved' && 'Saved'}
          {saveStatus === 'saving' && 'Saving…'}
          {saveStatus === 'unsaved' && (readOnly ? 'Unsaved changes' : 'Unsaved changes — saving shortly')}
          {saveStatus === 'error' && (
            <>
              Could not save. {saveError}{' '}
              <button type="button" className="pl-link" onClick={() => void save()}>
                Try again
              </button>
            </>
          )}
        </span>
        <span>{words} {words === 1 ? 'word' : 'words'}</span>
        <span>{summary ? `Last edited ${dateLabel(summary.last_edited_unix)}` : ''}</span>
      </footer>

      {publishing && (
        <PublishDialog
          path={path}
          hash={hashRef.current}
          title={title}
          onClose={() => {
            setPublishing(false);
            onChanged();
          }}
          onPublished={(r) => callbacks.current.onPublished(r, title)}
        />
      )}
      {returning && (
        <ReturnDialog
          onClose={() => setReturning(false)}
          onConfirm={(reason) => {
            setReturning(false);
            void run('return', (h) => api.returnToDraft(path, h, reason));
          }}
        />
      )}
      {importingAsset && (
        <ImportAssetDialog
          path={path}
          onClose={() => setImportingAsset(false)}
          onInsert={(block) => {
            const parts = safeSplit(sourceRef.current);
            setSource(joinSource({ ...parts, body: appendSourceBlock(parts.body, block) }));
            setImportingAsset(false);
            if (mode === 'visual') {
              setVisualError('');
              setMode('source');
              setModeNotice('Image inserted in Source view so image attributes and relative paths are preserved without loss.');
            }
          }}
        />
      )}
      {comparison && (
        <Dialog title={comparison.title} wide onClose={() => setComparison(null)} footer={<button type="button" className="pl-btn" onClick={() => setComparison(null)}>Close</button>}>
          {comparison.changes.length === 0 ? (
            <p>The two versions are identical.</p>
          ) : (
            <div className="pl-table-wrap">
              <table className="pl-table">
                <thead>
                  <tr>
                    <th scope="col">Line</th>
                    <th scope="col">{comparison.beforeLabel}</th>
                    <th scope="col">{comparison.afterLabel}</th>
                  </tr>
                </thead>
                <tbody>
                  {comparison.changes.map((c) => (
                    <tr key={c.line}>
                      <td>{c.line}</td>
                      <td className="pl-diff-before">{c.before ?? '—'}</td>
                      <td className="pl-diff-after">{c.after ?? '—'}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </Dialog>
      )}
    </div>
  );
}

function ReturnDialog({ onClose, onConfirm }: { onClose: () => void; onConfirm: (reason: string) => void }) {
  const [reason, setReason] = useState('');
  return (
    <Dialog
      title="Return to draft"
      onClose={onClose}
      footer={
        <>
          <button type="button" className="pl-btn" onClick={onClose}>
            Cancel
          </button>
          <button type="button" className="pl-btn pl-btn-primary" onClick={() => onConfirm(reason.trim() || 'Returned to draft for further changes')}>
            Return to draft
          </button>
        </>
      }
    >
      <p>The approval is withdrawn and you can edit the text again. It will need to be sent for approval again before it can be published.</p>
      <label className="pl-field">
        <span>Reason (optional)</span>
        <input data-autofocus value={reason} onChange={(e) => setReason(e.target.value)} />
      </label>
    </Dialog>
  );
}
