import { forwardRef, useEffect, useImperativeHandle, useRef, useState } from 'react';
import { EditorContent, useEditor } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import { Markdown } from '@tiptap/markdown';
import { visualEligibility } from '../format';
import { applyVisualBody } from '../roundtrip';

export type VisualResult = { ok: true; body: string } | { ok: false; error: string };
export type VisualHandle = { flush: () => VisualResult | null };

const urlPattern = /^(https?:\/\/[^\s)"<>]+|mailto:[^\s)"<>]+)$/;

/**
 * Rich-text editing for the subset of Markdown that round-trips without loss.
 * Constructs that cannot round-trip (quotes, code blocks, rules, hard breaks, underline) are switched off
 * so the editor can never produce something the source cannot represent; those need Source view.
 */
export const VisualEditor = forwardRef<VisualHandle, { body: string; readOnly: boolean; onEdit: () => void; onResult: (r: VisualResult) => void }>(function VisualEditor(
  { body, readOnly, onEdit, onResult },
  ref,
) {
  const original = useRef(body);
  const timer = useRef<number | undefined>(undefined);
  const report = useRef(onResult);
  report.current = onResult;
  const edited = useRef(onEdit);
  edited.current = onEdit;
  const [notice, setNotice] = useState('');
  const [linkOpen, setLinkOpen] = useState(false);
  const [href, setHref] = useState('https://');

  const editor = useEditor({
    extensions: [
      StarterKit.configure({ blockquote: false, codeBlock: false, horizontalRule: false, hardBreak: false, underline: false, trailingNode: false, link: { openOnClick: false } }),
      Markdown,
    ],
    content: body,
    contentType: 'markdown',
    editable: !readOnly,
    shouldRerenderOnTransaction: true,
    editorProps: {
      attributes: { 'aria-label': 'Document body', 'aria-multiline': 'true', role: 'textbox', spellcheck: 'true', lang: 'en-AU' },
      handlePaste(view, event) {
        event.preventDefault();
        const clipboard = event.clipboardData;
        const text = clipboard?.getData('text/plain') ?? '';
        if (!clipboard || clipboard.files.length || !text) {
          setNotice('Only plain text can be pasted here. Use Source view for anything else.');
          return true;
        }
        const plain = text.replace(/\r\n?/g, '\n').trim();
        if (plain.length > 262144 || !visualEligibility(plain) || /^#/m.test(plain)) {
          setNotice('That text includes formatting the visual editor cannot keep safely. Paste it in Source view instead.');
          return true;
        }
        setNotice('');
        const paragraphs = plain.split(/\n{2,}/).map((p) => p.replace(/\n/g, ' '));
        if (paragraphs.length === 1) view.dispatch(view.state.tr.insertText(paragraphs[0]));
        else editor?.commands.insertContent(paragraphs.map((p) => ({ type: 'paragraph', content: [{ type: 'text', text: p }] })));
        return true;
      },
      handleDrop(_view, event) {
        event.preventDefault();
        setNotice('Dragging content into the document is not supported. Use Source view to add images or tables.');
        return true;
      },
    },
    onUpdate: () => {
      edited.current();
      window.clearTimeout(timer.current);
      timer.current = window.setTimeout(() => {
        timer.current = undefined;
        report.current(compute());
      }, 250);
    },
  });

  function compute(): VisualResult {
    if (!editor) return { ok: false, error: 'Editor is not ready.' };
    try {
      return { ok: true, body: applyVisualBody(editor, original.current) };
    } catch (e) {
      return { ok: false, error: e instanceof Error ? e.message : String(e) };
    }
  }

  useImperativeHandle(ref, () => ({
    flush: () => {
      if (timer.current === undefined) return null;
      window.clearTimeout(timer.current);
      timer.current = undefined;
      const result = compute();
      report.current(result);
      return result;
    },
  }));

  useEffect(() => () => window.clearTimeout(timer.current), []);
  useEffect(() => {
    if (editor && editor.isEditable === readOnly) editor.setEditable(!readOnly, false);
  }, [editor, readOnly]);

  if (!editor) return null;
  const run = () => editor.chain().focus();
  const style = editor.isActive('heading', { level: 1 }) ? '1' : editor.isActive('heading', { level: 2 }) ? '2' : editor.isActive('heading', { level: 3 }) ? '3' : '0';
  const tool = (label: string, shortcut: string, active: boolean, action: () => void, text: string, disabled = false) => (
    <button type="button" className="pl-tool" aria-label={label} title={shortcut ? `${label} (${shortcut})` : label} aria-pressed={active} disabled={readOnly || disabled} onClick={action}>
      {text}
    </button>
  );

  return (
    <div className="pl-visual">
      <div className="pl-toolbar" role="toolbar" aria-label="Formatting">
        <select
          aria-label="Text style"
          value={style}
          disabled={readOnly}
          onChange={(e) => {
            const level = Number(e.target.value);
            if (level === 0) run().setParagraph().run();
            else run().setHeading({ level: level as 1 | 2 | 3 }).run();
          }}
        >
          <option value="0">Normal text</option>
          <option value="1">Heading 1</option>
          <option value="2">Heading 2</option>
          <option value="3">Heading 3</option>
        </select>
        <span className="pl-tool-gap" />
        {tool('Bold', 'Ctrl+B', editor.isActive('bold'), () => run().toggleBold().run(), 'B')}
        {tool('Italic', 'Ctrl+I', editor.isActive('italic'), () => run().toggleItalic().run(), 'I')}
        {tool('Strikethrough', 'Ctrl+Shift+S', editor.isActive('strike'), () => run().toggleStrike().run(), 'S')}
        {tool('Inline code', 'Ctrl+E', editor.isActive('code'), () => run().toggleCode().run(), '</>')}
        {tool('Link', '', editor.isActive('link') || linkOpen, () => setLinkOpen((v) => !v), 'Link')}
        <span className="pl-tool-gap" />
        {tool('Bulleted list', 'Ctrl+Shift+8', editor.isActive('bulletList'), () => run().toggleBulletList().run(), '• List')}
        {tool('Numbered list', 'Ctrl+Shift+7', editor.isActive('orderedList'), () => run().toggleOrderedList().run(), '1. List')}
        {tool('Indent', 'Tab', false, () => run().sinkListItem('listItem').run(), '→', !editor.can().sinkListItem('listItem'))}
        {tool('Outdent', 'Shift+Tab', false, () => run().liftListItem('listItem').run(), '←', !editor.can().liftListItem('listItem'))}
        <span className="pl-tool-gap" />
        {tool('Undo', 'Ctrl+Z', false, () => run().undo().run(), 'Undo', !editor.can().undo())}
        {tool('Redo', 'Ctrl+Y', false, () => run().redo().run(), 'Redo', !editor.can().redo())}
      </div>
      {linkOpen && !readOnly && (
        <form
          className="pl-linkbar"
          onSubmit={(e) => {
            e.preventDefault();
            const value = href.trim();
            if (!urlPattern.test(value)) {
              setNotice('Links must start with https://, http:// or mailto:.');
              return;
            }
            run().extendMarkRange('link').setMark('link', { href: value }).run();
            setNotice('');
            setLinkOpen(false);
          }}
        >
          <label>
            <span>Link address</span>
            <input value={href} onChange={(e) => setHref(e.target.value)} autoFocus />
          </label>
          <button type="submit" className="pl-btn pl-btn-small pl-btn-primary">
            Apply
          </button>
          <button
            type="button"
            className="pl-btn pl-btn-small"
            disabled={!editor.isActive('link')}
            onClick={() => {
              run().unsetMark('link').run();
              setLinkOpen(false);
            }}
          >
            Remove link
          </button>
        </form>
      )}
      {notice && (
        <p className="pl-notice" role="status">
          {notice}
        </p>
      )}
      <EditorContent editor={editor} className="pl-prose" />
    </div>
  );
});
