import { Editor } from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import { Markdown } from '@tiptap/markdown';
// Check editor-model fidelity; source syntax eligibility remains separately enforced.
export function assertRoundTrip(editor: Editor): string {
 const markdown=editor.getMarkdown();
 const copy=new Editor({extensions:[StarterKit,Markdown],content:markdown,contentType:'markdown'});
 try { if(JSON.stringify(copy.getJSON())!==JSON.stringify(editor.getJSON())) throw new Error('Visual edit cannot be serialised without loss.'); return markdown; }
 finally {copy.destroy();}
}
