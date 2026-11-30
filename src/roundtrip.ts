import { Editor } from '@tiptap/core';
import { editorExtensions } from './editor-extensions';
import { visualEligibility } from './format';
import { toSemantic } from './semantic';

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

  const copy = new Editor({ extensions: editorExtensions, content: markdown, contentType: 'markdown' });
  try {
    if (JSON.stringify(comparableDocument(copy)) !== JSON.stringify(comparableDocument(editor))) {
      throw new Error('Visual edit cannot be serialised without loss.');
    }
    return markdown;
  } finally {
    copy.destroy();
  }
}
