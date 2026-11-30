import React, { useState, useEffect } from 'react';
import { createRoot } from 'react-dom/client';
import { EditorContent, useEditor, useEditorState } from '@tiptap/react';
import { editorExtensions } from './editor-extensions';
import { splitSource, joinSource, visualEligibility } from './format';
import './style.css';
import { visualMarkdown } from './roundtrip';
import { WorkspacePanel } from './WorkspacePanel';

const initial = '---\nid: DEMO-001\ntitle: Example policy\n---\n## Purpose\n\nDescribe the purpose of this policy.\n\n## Scope\n\nDescribe who this policy applies to.\n';

function Visual({ source, onApply, onCancel }: { source: string; onApply: (s: string) => void; onCancel: () => void }) {
  const doc = splitSource(source);
  const editor = useEditor({ extensions: editorExtensions, content: doc.body, contentType: 'markdown' });
  const emphasis = useEditorState({
    editor,
    selector: ({editor}) => ({ bold: editor?.isActive('bold'), italic: editor?.isActive('italic'), strike: editor?.isActive('strike') }),
  });
  const [error, setError] = useState('');
  if (!editor) return null;
  return <section>
    <div className="toolbar">
      <button onClick={() => editor.chain().focus().setParagraph().run()}>Paragraph</button>
      <button onClick={() => editor.chain().focus().toggleHeading({level:2}).run()}>Heading 2</button>
      <button aria-pressed={emphasis?.bold ?? false} onClick={() => editor.chain().focus().toggleBold().run()}>Bold</button>
      <button aria-pressed={emphasis?.italic ?? false} onClick={() => editor.chain().focus().toggleItalic().run()}>Italic</button>
      <button aria-pressed={emphasis?.strike ?? false} onClick={() => editor.chain().focus().toggleStrike().run()}>Strikethrough</button>
      <button onClick={() => editor.chain().focus().toggleBulletList().run()}>Bullets</button>
      <button onClick={() => editor.chain().focus().toggleOrderedList().run()}>Numbered list</button>
      <button onClick={() => editor.chain().focus().toggleTaskList().run()}>Task list</button>
      <button onClick={() => editor.chain().focus().insertTable({rows: 2, cols: 2}).run()}>Insert table</button>
      <button onClick={() => editor.chain().focus().undo().run()}>Undo</button>
      <button onClick={() => editor.chain().focus().redo().run()}>Redo</button>
    </div>
    <EditorContent editor={editor}/>
    <div className="toolbar"><button onClick={() => {
      let body: string;
      try { body = visualMarkdown(editor); } catch(e) {setError(String(e));return;}
      onApply(joinSource({...doc, body}));
    }}>Apply to source</button><button onClick={onCancel}>Cancel visual changes</button></div>
    {error && <p role="alert">{error}</p>}
  </section>;
}

function App() {
  const [source, setSource] = useState(initial);
  const [visual, setVisual] = useState(false);
  const [error, setError] = useState('');
  const [baseline, setBaseline] = useState(initial);
  const dirty = source !== baseline;
  useEffect(()=>{const warn=(e:BeforeUnloadEvent)=>{if(dirty || visual){e.preventDefault();e.returnValue='';}};window.addEventListener('beforeunload',warn);return()=>window.removeEventListener('beforeunload',warn);},[dirty,visual]);
  return <main>
    <header><h1>PolicyLoop</h1><span>Phase 0 · Authoring spike</span></header>
    <p>Experimental editor. Experimental workspace writes; no approval or publication. Use synthetic documents only.</p>
    <WorkspacePanel disabled={visual} buffer={source} dirty={dirty} onRead={s=>{setSource(s);setBaseline(s);}} onSaved={setBaseline}/>
    <nav className="toolbar">
      <label>Open Markdown <input type="file" accept=".md,.markdown,text/plain" disabled={visual} onChange={async e => {
        const file = e.target.files?.[0]; if (!file) return;
        if (dirty && !window.confirm('Discard unsaved editor changes?')) return;
        // Standalone imports are not associated with a workspace save target.
        window.dispatchEvent(new Event('policyloop-detach'));
        if (file.size > 1024 * 1024) {setError('File exceeds 1 MiB spike limit.'); return;}
        try { const next = new TextDecoder('utf-8', {fatal:true}).decode(await file.arrayBuffer()); setSource(next); setBaseline(next); setError(''); } catch {setError('Unable to read UTF-8 source.');}
      }}/></label>
      <button disabled={visual} onClick={() => {
        try { const doc = splitSource(source); if (!visualEligibility(doc.body)) throw new Error('This document contains syntax not yet supported in visual mode. Source remains available.'); setError(''); setVisual(true); } catch(e) {setError(String(e));}
      }}>Visual editor</button>
      <button disabled={visual} onClick={() => {
        const url = URL.createObjectURL(new Blob([source], {type:'text/markdown;charset=utf-8'}));
        const a = document.createElement('a'); a.href=url; a.download='policy-draft.md'; a.click(); setTimeout(()=>URL.revokeObjectURL(url),1000);
      }}>Export draft copy</button>
    </nav>
    {error && <p role="alert">{error}</p>}
    {visual ? <Visual source={source} onApply={s=>{setSource(s);setVisual(false);}} onCancel={()=>setVisual(false)}/> : <label className="source">Markdown source<textarea value={source} onChange={e=>setSource(e.target.value)} spellCheck={false}/></label>}
  </main>;
}
createRoot(document.getElementById('root')!).render(<App/>);
