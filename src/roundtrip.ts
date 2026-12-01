import { Editor } from '@tiptap/core';
import type { AnyExtension } from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import { Markdown } from '@tiptap/markdown';
import { editorExtensions } from './editor-extensions';
import { richVisualEligibility, visualEligibility } from './format';
import { toSemantic } from './semantic';

const starterExtensions = [StarterKit, Markdown];

function create(extensions: AnyExtension[], body: string): Editor {
  return new Editor({ extensions, content: body, contentType: 'markdown' });
}

function comparableDocument(editor: Editor) {
  const doc = editor.getJSON();
  const blocks = doc.content ?? [];
  const last = blocks.at(-1);
  // StarterKit inserts an empty paragraph after a terminal table or image for cursor access.
  const preceding = blocks.at(-2)?.type;
  if (last?.type === 'paragraph' && !last.content?.length && (preceding === 'table' || preceding === 'image')) {
    doc.content = blocks.slice(0, -1);
  }
  return doc;
}

export function visualMarkdown(editor: Editor): string {
  const markdown = editor.getMarkdown();
  if (!visualEligibility(markdown)) {
    throw new Error('Unsupported formatting. Remove it or cancel and edit the source.');
  }
  toSemantic('', editor.getJSON());

  const copy = create(editorExtensions, markdown);
  try {
    if (JSON.stringify(comparableDocument(copy)) !== JSON.stringify(comparableDocument(editor))) {
      throw new Error('Visual edit cannot be serialised without loss.');
    }
    return markdown;
  } finally {
    copy.destroy();
  }
}

// Check source-to-editor and editor-to-source transitions. ProseMirror parity alone
// cannot identify source syntax already lost during the initial Markdown parse.
export function assertVisualEntry(body: string): void {
  if (!richVisualEligibility(body))
    throw new Error('This document contains syntax not yet supported in visual mode. Source remains available.');
  const editor = create(starterExtensions, body);
  try {
    const emitted = roundTrip(editor, starterExtensions);
    if (emitted.replace(/\r\n/g, '\n').trimEnd() !== body.replace(/\r\n/g, '\n').trimEnd())
      throw new Error('Visual entry would normalise source text. Edit in source mode instead.');
  } finally { editor.destroy(); }
}

// Check model fidelity before applying visual changes to the authoritative source.
function roundTrip(editor: Editor, extensions: AnyExtension[]): string {
  const markdown = editor.getMarkdown();
  if (!richVisualEligibility(markdown))
    throw new Error('Visual edit produced unsupported Markdown. Source remains unchanged.');
  const copy = create(extensions, markdown);
  try {
    if (JSON.stringify(copy.getJSON()) !== JSON.stringify(editor.getJSON()))
      throw new Error('Visual edit cannot be serialised without loss.');
    return markdown;
  } finally { copy.destroy(); }
}

export function assertRoundTrip(editor: Editor): string {
  return roundTrip(editor, editorExtensions);
}

// Preserve authoritative bytes when the visual model has not changed, including undo.
export function applyVisualBody(editor: Editor, original: string): string {
  assertVisualEntry(original);
  const initial = create(editorExtensions, original);
  try {
    if (JSON.stringify(initial.getJSON()) === JSON.stringify(editor.getJSON())) return original;
    const markdown = assertRoundTrip(editor);
    // Preserve the original uniform line-ending convention on changed bodies.
    return original.includes('\r\n') && !original.replace(/\r\n/g, '').includes('\n') ? markdown.replace(/\r?\n/g, '\r\n') : markdown;
  } finally { initial.destroy(); }
}
