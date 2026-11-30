import StarterKit from '@tiptap/starter-kit';
import { Markdown } from '@tiptap/markdown';
import { TaskItem, TaskList } from '@tiptap/extension-list';

const PolicyStarterKit = StarterKit.extend({
  addExtensions() {
    return (this.parent?.() ?? []).map(extension => extension.name !== 'orderedList' ? extension : extension.extend({
      renderMarkdown(node, helpers) {
        const start = node.attrs?.start ?? 1;
        return (node.content ?? []).map((item, index) => {
          const marker = `${start + index}. `;
          const [first, ...rest] = item.content ?? [];
          const indent = ' '.repeat(marker.length);
          const body = first ? helpers.renderChildren([first]) : '';
          return marker + body.split('\n').join('\n' + indent) + rest.map(block => {
            const separator = block.type === 'paragraph' ? '\n\n' : '\n';
            const lines = helpers.renderChildren([block]).split('\n');
            return separator + lines.map(line => line ? indent + line : '').join('\n');
          }).join('');
        }).join('\n');
      },
    }));
  },
});

export const editorExtensions = [PolicyStarterKit, TaskList, TaskItem.configure({nested: true}), Markdown];
