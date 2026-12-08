import { Editor } from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import { policyLists, replacedListOptions } from './policyLists';
import { Markdown } from '@tiptap/markdown';
import { richVisualEligibility } from './format';

// Check source-to-editor and editor-to-source transitions. ProseMirror parity alone
// cannot identify source syntax already lost during the initial Markdown parse.
function create(body: string): Editor {
  return new Editor({ extensions: [StarterKit.configure(replacedListOptions), ...policyLists, Markdown], content: body, contentType: 'markdown' });
}

export function assertVisualEntry(body: string): void {
  if (!richVisualEligibility(body))
    throw new Error('This document contains syntax not yet supported in visual mode. Source remains available.');
  const editor = create(body);
  try {
    const emitted = assertRoundTrip(editor);
    if (emitted.replace(/\r\n/g, '\n').trimEnd() !== body.replace(/\r\n/g, '\n').trimEnd())
      throw new Error('Visual entry would normalise source text. Edit in source mode instead.');
  } finally { editor.destroy(); }
}

// Check model fidelity before applying visual changes to the authoritative source.
export function assertRoundTrip(editor: Editor): string {
  const markdown = editor.getMarkdown();
  if (!richVisualEligibility(markdown))
    throw new Error('Visual edit produced unsupported Markdown. Source remains unchanged.');
  const copy = create(markdown);
  try {
    if (JSON.stringify(copy.getJSON()) !== JSON.stringify(editor.getJSON()))
      throw new Error('Visual edit cannot be serialised without loss.');
    return markdown;
  } finally { copy.destroy(); }
}

// Preserve authoritative bytes when the visual model has not changed, including undo.
export function applyVisualBody(editor: Editor, original: string): string {
  assertVisualEntry(original);
  const initial = create(original);
  try {
    if (JSON.stringify(initial.getJSON()) === JSON.stringify(editor.getJSON())) return original;
    const markdown=assertRoundTrip(editor);
    // Preserve the original uniform line-ending convention on changed bodies.
    return original.includes('\r\n')&&!original.replace(/\r\n/g,'').includes('\n')?markdown.replace(/\r?\n/g,'\r\n'):markdown;
  } finally { initial.destroy(); }
}
