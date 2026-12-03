import { useState, useEffect, useCallback } from 'react';
import { splitSource, joinSource } from '../format';
import '../tokens.css';
import '../style.css';
import { appendSourceBlock, replaceComponentReference, replaceUniqueSourceBlock } from '../sourceInsert';
import { SourceInsertPanel } from '../SourceInsertPanel';
import { MetadataPanel } from '../MetadataPanel';
import { WorkspacePanel } from '../WorkspacePanel';
import { AppShell } from '../AppShell';
import { emptySession, type AppView, type DocumentPane, type WorkspaceSession } from '../shell';

const initial = '---\nid: DEMO-001\ntitle: Example policy\n---\n## Purpose\n\nDescribe the purpose of this policy.\n\n## Scope\n\nDescribe who this policy applies to.\n';

export type Attach = { name: string; source: string; output: string };

/** Advanced maintenance tools from before the desktop rebuild. Reached from Settings > Maintenance. */
export function LegacyApp({ attach }: { attach?: Attach }) {
  const [source, setSource] = useState(initial);
  const [error, setError] = useState('');
  const [workspaceBusy, setWorkspaceBusy] = useState(false);
  const [baseline, setBaseline] = useState(initial);
  const [view, setView] = useState<AppView>(attach ? 'library' : 'welcome');
  const [documentPane, setDocumentPane] = useState<DocumentPane>('edit');
  const [session, setSession] = useState<WorkspaceSession>(emptySession);
  const dirty = source !== baseline;

  const navigate = useCallback(
    (next: AppView) => {
      if (dirty && next === 'welcome' && !window.confirm('Leave with unsaved editor changes?')) return;
      setView(next);
      if (next === 'document') setDocumentPane('edit');
    },
    [dirty],
  );

  useEffect(() => {
    const warn = (e: BeforeUnloadEvent) => {
      if (dirty) {
        e.preventDefault();
        e.returnValue = '';
      }
    };
    window.addEventListener('beforeunload', warn);
    return () => window.removeEventListener('beforeunload', warn);
  }, [dirty]);

  const editorSlot = (
    <>
      <SourceInsertPanel
        source={source}
        onReplaceBlock={(previous, next) => {
          const doc = splitSource(source);
          setSource(joinSource({ ...doc, body: replaceUniqueSourceBlock(doc.body, previous, next) }));
        }}
        onReplace={(previous, next) => {
          const doc = splitSource(source);
          setSource(joinSource({ ...doc, body: replaceComponentReference(doc.body, previous, next) }));
        }}
        disabled={workspaceBusy}
        onInsert={(body) =>
          setSource((previous) => {
            const doc = splitSource(previous);
            return joinSource({ ...doc, body: appendSourceBlock(doc.body, body) });
          })
        }
      />
      <nav className="toolbar editor-actions">
        <label>
          Open Markdown
          <input
            type="file"
            accept=".md,.markdown,text/plain"
            disabled={workspaceBusy}
            onChange={async (e) => {
              const file = e.target.files?.[0];
              if (!file) return;
              if (dirty && !window.confirm('Discard unsaved editor changes?')) return;
              if (file.size > 1024 * 1024) {
                setError('File exceeds 1 MiB spike limit.');
                return;
              }
              try {
                const next = new TextDecoder('utf-8', { fatal: true }).decode(await file.arrayBuffer());
                window.dispatchEvent(new Event('policyloop-detach'));
                setSource(next);
                setBaseline(next);
                setError('');
              } catch {
                setError('Unable to read UTF-8 source.');
              }
            }}
          />
        </label>
        <button
          type="button"
          className="btn-tertiary"
          disabled={workspaceBusy}
          onClick={() => {
            const url = URL.createObjectURL(new Blob([source], { type: 'text/markdown;charset=utf-8' }));
            const a = document.createElement('a');
            a.href = url;
            a.download = 'policy-draft.md';
            a.click();
            setTimeout(() => URL.revokeObjectURL(url), 1000);
          }}
        >
          Export draft copy
        </button>
      </nav>
      {error && <p role="alert">{error}</p>}
      <section id="document-editor" tabIndex={-1} aria-label="Document editor">
        <label className="source">
          Markdown source
          <textarea className="source-editor" disabled={workspaceBusy} value={source} onChange={(e) => setSource(e.target.value)} spellCheck={false} />
        </label>
      </section>
    </>
  );

  return (
    <AppShell view={view} onNavigate={navigate} session={session} dirty={dirty} visual={false}>
      <WorkspacePanel
        attach={attach}
        view={view}
        documentPane={documentPane}
        onDocumentPane={setDocumentPane}
        onNavigate={navigate}
        onSessionChange={setSession}
        onBusy={setWorkspaceBusy}
        disabled={false}
        buffer={source}
        dirty={dirty}
        onRead={(s) => {
          setSource(s);
          setBaseline(s);
          setDocumentPane('edit');
        }}
        onSaved={setBaseline}
        editorSlot={editorSlot}
        metadataSlot={<MetadataPanel source={source} disabled={workspaceBusy} onChange={setSource} />}
      />
    </AppShell>
  );
}


