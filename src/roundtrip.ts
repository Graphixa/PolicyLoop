import { Editor } from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import { Markdown } from '@tiptap/markdown';
import { visualEligibility } from './format';
import { toSemantic } from './semantic';

export function visualMarkdown(editor: Editor): string {
  const markdown = editor.getMarkdown();
  if (!visualEligibility(markdown)) {
    throw new Error('Unsupported formatting. Remove it or cancel and edit the source.');
  }
  toSemantic('', editor.getJSON());

  const copy = new Editor({ extensions: [StarterKit, Markdown], content: markdown, contentType: 'markdown' });
  try {
    if (JSON.stringify(copy.getJSON()) !== JSON.stringify(editor.getJSON())) {
      throw new Error('Visual edit cannot be serialised without loss.');
    }
    return markdown;
  } finally {
    copy.destroy();
  }
}
