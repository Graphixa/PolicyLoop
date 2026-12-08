import { forwardRef, useCallback, useEffect, useImperativeHandle, useMemo, useRef, useState } from 'react';
import { EditorContent, useEditor } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import { policyLists, replacedListOptions } from '../policyLists';
import { Markdown } from '@tiptap/markdown';
import type { Editor } from '@tiptap/core';
import { Fragment, Slice } from '@tiptap/pm/model';
import { applyVisualBody } from '../roundtrip';

export type VisualResult = { ok: true; body: string } | { ok: false; error: string };
export type VisualHandle = { flush: () => VisualResult | null };

const urlPattern = /^(https?:\/\/[^\s)"<>]+|mailto:[^\s)"<>]+)$/;
const safeLinkText = /^(?!\s*$)[^\u0000-\u001f\u007f]+$/u;

type InsertId = 'paragraph' | 'h1' | 'h2' | 'h3' | 'bulletList' | 'orderedList' | 'link' | 'image';
type InsertOption = { id: InsertId; label: string; hint: string; keywords: string };

const INSERT_OPTIONS: InsertOption[] = [
  { id: 'paragraph', label: 'Normal text', hint: 'Paragraph', keywords: 'normal text paragraph p' },
  { id: 'h1', label: 'Heading 1', hint: 'Main heading', keywords: 'h1 heading 1 title' },
  { id: 'h2', label: 'Heading 2', hint: 'Section heading', keywords: 'h2 heading 2 section' },
  { id: 'h3', label: 'Heading 3', hint: 'Subsection', keywords: 'h3 heading 3 subsection' },
  { id: 'bulletList', label: 'Bulleted list', hint: 'Bullet points', keywords: 'ul bulleted list points' },
  { id: 'orderedList', label: 'Numbered list', hint: '1, 2, 3', keywords: 'ol numbered ordered list' },
  { id: 'link', label: 'Link', hint: 'Web or email link', keywords: 'link url web email' },
];

const IMAGE_OPTION: InsertOption = { id: 'image', label: 'Image', hint: 'Import raster image (Source)', keywords: 'image picture photo asset png jpg gif' };

type SlashState = { from: number; to: number; query: string };

function readSlash(ed: Editor): SlashState | null {
  const { selection } = ed.state;
  if (!selection.empty || ed.isActive('code')) return null;
  const { $from } = selection;
  const before = $from.parent.textBetween(0, $from.parentOffset, '\ufffc', '\ufffc');
  const match = /(?:^|\s)\/([a-z0-9 ]{0,20})$/i.exec(before);
  if (!match) return null;
  const query = match[1];
  const from = $from.pos - query.length - 1;
  return { from, to: $from.pos, query };
}

/**
 * Rich-text editing for the subset of Markdown that round-trips without loss.
 * Constructs that cannot round-trip (quotes, code blocks, rules, hard breaks, underline) are switched off
 * so the editor can never produce something the source cannot represent; those need Source view.
 */
export const VisualEditor = forwardRef<VisualHandle, { body: string; readOnly: boolean; onEdit: () => void; onResult: (r: VisualResult) => void; onInsertImage?: () => void }>(function VisualEditor(
  { body, readOnly, onEdit, onResult, onInsertImage },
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
  const [linkText, setLinkText] = useState('');
  const [insertOpen, setInsertOpen] = useState(false);
  const [slash, setSlash] = useState<SlashState | null>(null);
  const [slashIndex, setSlashIndex] = useState(0);
  const dismissedSlashFrom = useRef<number | null>(null);
  const slashRef = useRef<SlashState | null>(null);
  const slashItemsRef = useRef<InsertOption[]>([]);
  const slashIndexRef = useRef(0);
  const runInsertRef = useRef<(id: InsertId, range?: { from: number; to: number }) => void>(() => undefined);

  const options = useMemo(() => (onInsertImage ? [...INSERT_OPTIONS, IMAGE_OPTION] : INSERT_OPTIONS), [onInsertImage]);
  const slashItems = useMemo(() => {
    if (!slash) return [];
    const q = slash.query.trim().toLowerCase();
    if (!q) return options;
    return options.filter((o) => o.label.toLowerCase().includes(q) || o.keywords.includes(q));
  }, [slash, options]);

  slashRef.current = slash;
  slashItemsRef.current = slashItems;
  slashIndexRef.current = slashIndex;

  const syncSlash = useCallback(
    (ed: Editor) => {
      if (readOnly) {
        setSlash(null);
        return;
      }
      const next = readSlash(ed);
      if (!next) {
        dismissedSlashFrom.current = null;
        setSlash(null);
        return;
      }
      if (dismissedSlashFrom.current === next.from) {
        setSlash(null);
        return;
      }
      dismissedSlashFrom.current = null;
      setSlash(next);
      setSlashIndex(0);
    },
    [readOnly],
  );

  const editor = useEditor({
    extensions: [
      StarterKit.configure({ ...replacedListOptions, blockquote: false, codeBlock: false, horizontalRule: false, hardBreak: false, underline: false, trailingNode: false, link: { openOnClick: false } }),
      ...policyLists,
      Markdown,
    ],
    content: body,
    contentType: 'markdown',
    editable: !readOnly,
    shouldRerenderOnTransaction: true,
    editorProps: {
      attributes: { 'aria-label': 'Document body', 'aria-multiline': 'true', role: 'textbox', spellcheck: 'true', lang: 'en-AU' },
      handleKeyDown(_view, event) {
        const activeSlash = slashRef.current;
        const items = slashItemsRef.current;
        if (!activeSlash) return false;
        if (event.key === 'Escape') {
          event.preventDefault();
          dismissedSlashFrom.current = activeSlash.from;
          setSlash(null);
          return true;
        }
        if (items.length === 0) return false;
        if (event.key === 'ArrowDown') {
          event.preventDefault();
          setSlashIndex((i) => (i + 1) % items.length);
          return true;
        }
        if (event.key === 'ArrowUp') {
          event.preventDefault();
          setSlashIndex((i) => (i - 1 + items.length) % items.length);
          return true;
        }
        if (event.key === 'Enter' || event.key === 'Tab') {
          event.preventDefault();
          const chosen = items[slashIndexRef.current] ?? items[0];
          if (chosen) runInsertRef.current(chosen.id, { from: activeSlash.from, to: activeSlash.to });
          return true;
        }
        return false;
      },
      handlePaste(view, event) {
        event.preventDefault();
        const clipboard = event.clipboardData;
        const text = clipboard?.getData('text/plain') ?? '';
        if (!clipboard || clipboard.files.length || !text) {
          setNotice('Only plain text can be pasted here. Use Source view for anything else.');
          return true;
        }
        const plain = text.replace(/\r\n?/g, '\n');
        if (plain.length > 262144 || /[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f]/.test(plain)) {
          setNotice('That text includes formatting the visual editor cannot keep safely. Paste it in Source view instead.');
          return true;
        }
        setNotice('');
        const paragraphs = plain.split(/\n{2,}/).map((p) => p.replace(/\n/g, ' '));
        const nodes = paragraphs.map(p => view.state.schema.nodes.paragraph.create(null, p ? view.state.schema.text(p) : undefined));
        // An open slice merges its first/last paragraph at the selection while retaining internal breaks.
        view.dispatch(view.state.tr.replaceSelection(new Slice(Fragment.fromArray(nodes), 1, 1)).scrollIntoView());
        return true;
      },
      handleDrop(_view, event) {
        event.preventDefault();
        setNotice('Dragging content into the document is not supported. Use Source view to add images or tables.');
        return true;
      },
    },
    onSelectionUpdate: ({ editor: ed }) => syncSlash(ed),
    onUpdate: ({ editor: ed }) => {
      syncSlash(ed);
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
    if (readOnly) {
      setSlash(null);
      setInsertOpen(false);
    }
  }, [editor, readOnly]);

  const openLinkBar = useCallback(() => {
    if (!editor) return;
    const existing = editor.getAttributes('link').href as string | undefined;
    setHref(existing || 'https://');
    setLinkText('');
    setLinkOpen(true);
    setNotice('');
  }, [editor]);

  const executeInsert = useCallback(
    (id: InsertId, range?: { from: number; to: number }) => {
      if (!editor || readOnly) return;
      setInsertOpen(false);
      setSlash(null);
      dismissedSlashFrom.current = null;
      let chain = editor.chain().focus();
      if (range) chain = chain.deleteRange(range);
      switch (id) {
        case 'paragraph':
          chain.setParagraph().run();
          break;
        case 'h1':
          chain.setHeading({ level: 1 }).run();
          break;
        case 'h2':
          chain.setHeading({ level: 2 }).run();
          break;
        case 'h3':
          chain.setHeading({ level: 3 }).run();
          break;
        case 'bulletList':
          chain.toggleBulletList().run();
          break;
        case 'orderedList':
          chain.toggleOrderedList().run();
          break;
        case 'link':
          if (range) chain.run();
          openLinkBar();
          break;
        case 'image':
          if (range) chain.run();
          onInsertImage?.();
          break;
      }
    },
    [editor, readOnly, openLinkBar, onInsertImage],
  );
  runInsertRef.current = executeInsert;

  if (!editor) return null;
  const run = () => editor.chain().focus();
  const style = editor.isActive('heading', { level: 1 }) ? '1' : editor.isActive('heading', { level: 2 }) ? '2' : editor.isActive('heading', { level: 3 }) ? '3' : '0';
  const tool = (label: string, shortcut: string, active: boolean, action: () => void, text: string, disabled = false) => (
    <button type="button" className="pl-tool" aria-label={label} title={shortcut ? `${label} (${shortcut})` : label} aria-pressed={active} disabled={readOnly || disabled} onClick={action}>
      {text}
    </button>
  );
  const needsLinkText = editor.state.selection.empty && !editor.isActive('link');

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
        <div className="pl-menu-wrap">
          <button
            type="button"
            className="pl-tool"
            aria-haspopup="menu"
            aria-expanded={insertOpen}
            disabled={readOnly}
            onClick={() => setInsertOpen((v) => !v)}
          >
            + Insert
          </button>
          {insertOpen && !readOnly && (
            <div
              className="pl-menu"
              role="menu"
              aria-label="Insert at cursor"
              onKeyDown={(e) => {
                if (e.key === 'Escape') {
                  e.stopPropagation();
                  setInsertOpen(false);
                }
              }}
            >
              <div className="pl-menu-head">Insert at cursor (or type /)</div>
              {options.map((item) => (
                <button
                  key={item.id}
                  type="button"
                  role="menuitem"
                  className="pl-menu-item"
                  onClick={() => executeInsert(item.id)}
                >
                  <span>{item.label}</span>
                  <small>{item.hint}</small>
                </button>
              ))}
            </div>
          )}
        </div>
        <span className="pl-tool-gap" />
        {tool('Bold', 'Ctrl+B', editor.isActive('bold'), () => run().toggleBold().run(), 'B')}
        {tool('Italic', 'Ctrl+I', editor.isActive('italic'), () => run().toggleItalic().run(), 'I')}
        {tool('Strikethrough', 'Ctrl+Shift+S', editor.isActive('strike'), () => run().toggleStrike().run(), 'S')}
        {tool('Inline code', 'Ctrl+E', editor.isActive('code'), () => run().toggleCode().run(), '</>')}
        {tool('Link', '', editor.isActive('link') || linkOpen, () => (linkOpen ? setLinkOpen(false) : openLinkBar()), 'Link')}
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
          onKeyDown={(e) => {
            if (e.key === 'Escape') {
              e.stopPropagation();
              setLinkOpen(false);
              editor.commands.focus();
            }
          }}
          onSubmit={(e) => {
            e.preventDefault();
            const value = href.trim();
            if (!urlPattern.test(value)) {
              setNotice('Links must start with https://, http:// or mailto:.');
              return;
            }
            if (needsLinkText) {
              const label = linkText.trim();
              if (!label || !safeLinkText.test(label)) {
                setNotice('Enter plain link text (letters, numbers, spaces and basic punctuation) to insert a link here.');
                return;
              }
              run()
                .insertContent({ type: 'text', text: label, marks: [{ type: 'link', attrs: { href: value } }] })
                .run();
            } else {
              run().extendMarkRange('link').setMark('link', { href: value }).run();
            }
            setNotice('');
            setLinkOpen(false);
          }}
        >
          {needsLinkText && (
            <label>
              <span>Link text</span>
              <input value={linkText} onChange={(e) => setLinkText(e.target.value)} placeholder="Policy guidance" autoFocus />
            </label>
          )}
          <label>
            <span>Link address</span>
            <input value={href} onChange={(e) => setHref(e.target.value)} autoFocus={!needsLinkText} />
          </label>
          <button type="submit" className="pl-btn pl-btn-small pl-btn-primary">
            Apply
          </button>
          {editor.isActive('link') && (
            <button
              type="button"
              className="pl-btn pl-btn-small"
              onClick={() => {
                run().unsetMark('link').run();
                setLinkOpen(false);
              }}
            >
              Remove link
            </button>
          )}
          <button
            type="button"
            className="pl-btn pl-btn-small"
            onClick={() => {
              setLinkOpen(false);
              editor.commands.focus();
            }}
          >
            Cancel
          </button>
        </form>
      )}
      {notice && (
        <p className="pl-notice" role="status">
          {notice}
        </p>
      )}
      <EditorContent editor={editor} className="pl-prose" />
      {slash && !readOnly && (
        <div className="pl-slash-dock" role="listbox" aria-label="Insert at cursor">
          <div className="pl-menu-head">Insert at cursor</div>
          {slashItems.length === 0 ? (
            <p className="pl-muted" style={{ margin: '4px 8px' }}>
              No matching command
            </p>
          ) : (
            slashItems.map((item, i) => (
              <button
                key={item.id}
                type="button"
                role="option"
                aria-selected={i === slashIndex}
                className={`pl-menu-item${i === slashIndex ? ' is-selected' : ''}`}
                onMouseDown={(e) => e.preventDefault()}
                onClick={() => executeInsert(item.id, { from: slash.from, to: slash.to })}
              >
                <span>{item.label}</span>
                <small>{item.hint}</small>
              </button>
            ))
          )}
        </div>
      )}
    </div>
  );
});
