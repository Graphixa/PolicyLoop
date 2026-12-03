import React, { useState, useEffect, useCallback } from 'react';
import { EditorContent, useEditor } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import { Markdown } from '@tiptap/markdown';
import { splitSource, joinSource, visualEligibility, richVisualEligibility } from '../format';
import '../tokens.css';
import '../style.css';
import { applyVisualBody, assertVisualEntry } from '../roundtrip';
import { appendSourceBlock, replaceComponentReference, replaceUniqueSourceBlock } from '../sourceInsert';
import { SourceInsertPanel } from '../SourceInsertPanel';
import { MetadataPanel } from '../MetadataPanel';
import { WorkspacePanel } from '../WorkspacePanel';
import { AppShell } from '../AppShell';
import { emptySession, type AppView, type DocumentPane, type WorkspaceSession } from '../shell';

const initial = '---\nid: DEMO-001\ntitle: Example policy\n---\n## Purpose\n\nDescribe the purpose of this policy.\n\n## Scope\n\nDescribe who this policy applies to.\n';

function Visual({ source, onApply, onCancel }: { source: string; onApply: (s: string) => void; onCancel: () => void }) {
  const doc = splitSource(source);
  const [error, setError] = useState('');
  const [linkUrl, setLinkUrl] = useState('https://');
  const editor = useEditor({
    extensions: [StarterKit, Markdown],
    content: doc.body,
    contentType: 'markdown',
    shouldRerenderOnTransaction: true,
    editorProps: {
      handlePaste(view, event) {
        event.preventDefault();
        const clipboard = event.clipboardData;
        if (!clipboard || clipboard.files.length || !Array.from(clipboard.types).includes('text/plain')) {
          setError('Only plain text can be pasted in visual mode. Import files using the asset controls.');
          return true;
        }
        const text = clipboard.getData('text/plain');
        if (text.length > 262144 || !visualEligibility(text) || text.includes('\n') || text.includes('\r')) {
          setError('Paste contains unsupported syntax or exceeds the visual editor limit. Paste in source mode instead.');
          return true;
        }
        view.dispatch(view.state.tr.insertText(text));
        setError('');
        return true;
      },
      handleDrop(_view, event) {
        event.preventDefault();
        setError('Drag and drop is not supported in visual mode. Use source or asset import controls.');
        return true;
      },
    },
  });
  if (!editor) return null;
  return (
    <section className="visual-editor">
      <div className="toolbar" role="toolbar" aria-label="Visual formatting">
        <button type="button" onClick={() => editor.chain().focus().setParagraph().run()}>
          Paragraph
        </button>
        <button type="button" onClick={() => editor.chain().focus().toggleHeading({ level: 2 }).run()}>
          Heading 2
        </button>
        <button type="button" onClick={() => editor.chain().focus().toggleBold().run()} aria-pressed={editor.isActive('bold')}>
          Bold
        </button>
        <button type="button" onClick={() => editor.chain().focus().toggleItalic().run()} aria-pressed={editor.isActive('italic')}>
          Italic
        </button>
        <button type="button" onClick={() => editor.chain().focus().toggleStrike().run()} aria-pressed={editor.isActive('strike')}>
          Strikethrough
        </button>
        <button type="button" onClick={() => editor.chain().focus().toggleCode().run()} aria-pressed={editor.isActive('code')}>
          Code
        </button>
        <label>
          Link URL <input value={linkUrl} onChange={(e) => setLinkUrl(e.target.value)} aria-label="Link URL" />
        </label>
        <button
          type="button"
          onClick={() => {
            const href = linkUrl.trim();
            if (!/^(https?:\/\/[^\s)"<>]+|mailto:[^\s)"<>]+)$/.test(href)) {
              setError('Link URL must be http(s) or mailto.');
              return;
            }
            editor.chain().focus().extendMarkRange('link').setMark('link', { href }).run();
            setError('');
          }}
          aria-pressed={editor.isActive('link')}
        >
          Apply link
        </button>
        <button type="button" disabled={!editor.isActive('link')} onClick={() => editor.chain().focus().unsetMark('link').run()}>
          Remove link
        </button>
        <button type="button" onClick={() => editor.chain().focus().toggleBulletList().run()} aria-pressed={editor.isActive('bulletList')}>
          Bullet list
        </button>
        <button type="button" onClick={() => editor.chain().focus().toggleOrderedList().run()} aria-pressed={editor.isActive('orderedList')}>
          Numbered list
        </button>
        <button type="button" disabled={!editor.can().sinkListItem('listItem')} onClick={() => editor.chain().focus().sinkListItem('listItem').run()}>
          Indent list item
        </button>
        <button type="button" disabled={!editor.can().liftListItem('listItem')} onClick={() => editor.chain().focus().liftListItem('listItem').run()}>
          Outdent list item
        </button>
        <button type="button" onClick={() => editor.chain().focus().undo().run()}>
          Undo
        </button>
        <button type="button" onClick={() => editor.chain().focus().redo().run()}>
          Redo
        </button>
        <button type="button" className="btn-secondary" onClick={onCancel}>
          Switch to source
        </button>
      </div>
      <p className="helper-text">
        Visual mode supports paragraphs, headings, bold, italic, nested strong/emphasis, strikethrough, inline code, http(s)/mailto links, and
        canonical lists when round-trip checks succeed. Other formatting requires source mode.
      </p>
      <div className="doc-canvas">
        <p className="doc-title-chrome">Title from metadata</p>
        <EditorContent editor={editor} aria-label="Visual document editor" />
      </div>
      <div className="toolbar">
        <button
          type="button"
          className="btn-primary"
          onClick={() => {
            let body: string;
            try {
              body = applyVisualBody(editor, doc.body);
            } catch (e) {
              setError(String(e));
              return;
            }
            if (!richVisualEligibility(body)) {
              setError('Unsupported formatting. Remove it or cancel and edit the source.');
              return;
            }
            onApply(joinSource({ ...doc, body }));
          }}
        >
          Apply to source
        </button>
        <button type="button" className="btn-secondary" onClick={onCancel}>
          Cancel visual changes
        </button>
      </div>
      {error && <p role="alert">{error}</p>}
    </section>
  );
}

export type Attach = { name: string; source: string; output: string };

/** Advanced maintenance tools from before the desktop rebuild. Reached from Settings > Maintenance. */
export function LegacyApp({ attach }: { attach?: Attach }) {
  const [source, setSource] = useState(initial);
  const [visual, setVisual] = useState(false);
  const [error, setError] = useState('');
  const [workspaceBusy, setWorkspaceBusy] = useState(false);
  const [baseline, setBaseline] = useState(initial);
  const [view, setView] = useState<AppView>(attach ? 'library' : 'welcome');
  const [documentPane, setDocumentPane] = useState<DocumentPane>('edit');
  const [session, setSession] = useState<WorkspaceSession>(emptySession);
  const dirty = source !== baseline;

  const navigate = useCallback(
    (next: AppView) => {
      if (visual && next !== 'document' && !window.confirm('Leave visual editing without applying changes?')) return;
      if (dirty && next === 'welcome' && !window.confirm('Leave with unsaved editor changes?')) return;
      if (visual && next !== 'document') setVisual(false);
      setView(next);
      if (next === 'document') setDocumentPane('edit');
    },
    [dirty, visual],
  );

  useEffect(() => {
    const warn = (e: BeforeUnloadEvent) => {
      if (dirty || visual) {
        e.preventDefault();
        e.returnValue = '';
      }
    };
    window.addEventListener('beforeunload', warn);
    return () => window.removeEventListener('beforeunload', warn);
  }, [dirty, visual]);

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
        disabled={visual || workspaceBusy}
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
            disabled={visual || workspaceBusy}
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
          className="btn-secondary"
          disabled={visual || workspaceBusy}
          onClick={() => {
            try {
              const doc = splitSource(source);
              assertVisualEntry(doc.body);
              setError('');
              setVisual(true);
            } catch (e) {
              setError(String(e));
            }
          }}
        >
          Visual editor
        </button>
        <button
          type="button"
          className="btn-tertiary"
          disabled={visual || workspaceBusy}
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
        {visual ? (
          <Visual
            source={source}
            onApply={(s) => {
              setSource(s);
              setVisual(false);
            }}
            onCancel={() => setVisual(false)}
          />
        ) : (
          <label className="source">
            Markdown source
            <textarea className="source-editor" disabled={workspaceBusy} value={source} onChange={(e) => setSource(e.target.value)} spellCheck={false} />
          </label>
        )}
      </section>
    </>
  );

  return (
    <AppShell view={view} onNavigate={navigate} session={session} dirty={dirty} visual={visual}>
      <WorkspacePanel
        attach={attach}
        view={view}
        documentPane={documentPane}
        onDocumentPane={(pane) => {
          if (visual && pane !== 'edit' && !window.confirm('Leave visual editing without applying changes?')) return;
          if (visual && pane !== 'edit') setVisual(false);
          setDocumentPane(pane);
        }}
        onNavigate={navigate}
        onSessionChange={setSession}
        onBusy={setWorkspaceBusy}
        disabled={visual}
        buffer={source}
        dirty={dirty}
        onRead={(s) => {
          setSource(s);
          setBaseline(s);
          setDocumentPane('edit');
        }}
        onSaved={setBaseline}
        editorSlot={editorSlot}
        metadataSlot={<MetadataPanel source={source} disabled={visual || workspaceBusy} onChange={setSource} />}
      />
    </AppShell>
  );
}


