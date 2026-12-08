import type { JSONContent, MarkdownParseHelpers, MarkdownRendererHelpers, MarkdownToken } from '@tiptap/core';
import { BulletList, OrderedList, ListItem } from '@tiptap/extension-list';

// Tiptap 3.7's default list adapter flattens paragraph separators and uses a fixed
// two-space continuation indent. Keep CommonMark content-column indentation so
// the native parser sees the same steps, paragraphs and substeps as the editor.
function renderList(node: JSONContent, helpers: MarkdownRendererHelpers): string {
  const items = node.content ?? [];
  const loose = items.some(item => (item.content ?? []).filter(child => child.type === 'paragraph').length > 1);
  return items.map((item, index) => {
    const marker = node.type === 'orderedList' ? `${Number(node.attrs?.start ?? 1) + index}. ` : '- ';
    const indent = ' '.repeat(marker.length);
    return (item.content ?? []).map((child, i) => {
      const text = helpers.renderChildren([child]);
      const indented = text.split('\n').map(line => line ? indent + line : '').join('\n');
      if (i === 0) return marker + text.split('\n').join('\n' + indent);
      return (child.type === 'paragraph' ? '\n\n' : '\n') + indented;
    }).join('');
  }).join(loose ? '\n\n' : '\n');
}

function parseItem(token: MarkdownToken, helpers: MarkdownParseHelpers): JSONContent {
  const content = (token.tokens ?? []).flatMap(child => {
    if (child.type === 'space') return [];
    if (child.type === 'text') {
      const inline = helpers.parseInline(child.tokens ?? [{ type: 'text', text: child.text ?? '' }]);
      return [helpers.createNode('paragraph', undefined, inline)];
    }
    return helpers.parseChildren([child]);
  });
  return helpers.createNode('listItem', undefined, content.length ? content : [helpers.createNode('paragraph')]);
}

const PolicyListItem = ListItem.extend({ parseMarkdown: parseItem });
const PolicyBulletList = BulletList.extend({ renderMarkdown: renderList });
const PolicyOrderedList = OrderedList.extend({
  // Use the standard lexer for ordered and bullet lists alike; the custom
  // upstream tokenizer otherwise accepts a different grammar from Rust.
  markdownTokenizer: { name: 'policyOrderedList', level: 'block', start: () => -1, tokenize: () => undefined },
  parseMarkdown(token: MarkdownToken, helpers: MarkdownParseHelpers) {
    if (token.type !== 'list' || !token.ordered) return [];
    return helpers.createNode('orderedList', { start: token.start ?? 1 }, helpers.parseChildren(token.items ?? []));
  },
  renderMarkdown: renderList,
});

export const policyLists = [PolicyBulletList, PolicyOrderedList, PolicyListItem];
export const replacedListOptions = { bulletList: false, orderedList: false, listItem: false } as const;
