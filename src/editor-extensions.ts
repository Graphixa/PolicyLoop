import StarterKit from '@tiptap/starter-kit';
import { Markdown } from '@tiptap/markdown';
import { TaskItem, TaskList } from '@tiptap/extension-list';
import { Table, TableCell, TableHeader, TableRow } from '@tiptap/extension-table';
import { Node, type MarkdownToken } from '@tiptap/core';
import { isImageReference } from './format';

type MarkdownCell = {tokens: MarkdownToken[]};

const ImageReference = Node.create({
  name: 'image',
  group: 'block',
  atom: true,
  addAttributes() {
    return {path: {default: ''}, alt: {default: ''}};
  },
  parseMarkdown(token, helpers) {
    const path = token.href;
    const alt = token.text;
    if (typeof path !== 'string' || typeof alt !== 'string' || !isImageReference(path, alt) || token.title) {
      throw new Error('Unsupported image reference');
    }
    return helpers.createNode('image', {path, alt});
  },
  renderMarkdown(node) {
    return `![${node.attrs?.alt}](${node.attrs?.path})`;
  },
  renderHTML({node}) {
    return ['figure', {class: 'image-reference'},
      ['figcaption', {}, node.attrs.alt],
      ['code', {}, node.attrs.path],
    ];
  },
});

const cellAlignment = {
  default: null,
  renderHTML: (attributes: Record<string, unknown>) => ['left', 'center', 'right'].includes(String(attributes.align))
    ? {style: `text-align: ${attributes.align}`}
    : {},
};
const PolicyTable = Table.extend({
  parseMarkdown(token, helpers) {
    const alignments = token.align ?? [];
    const makeRow = (cells: MarkdownCell[] | undefined, type: 'tableHeader' | 'tableCell') =>
      helpers.createNode('tableRow', {}, (cells ?? []).map((cell, index) =>
        helpers.createNode(type, {align: alignments[index] ?? null}, [
          {type: 'paragraph', content: helpers.parseInline(cell.tokens)},
        ])));
    return helpers.createNode('table', {}, [
      makeRow(token.header, 'tableHeader'),
      ...(token.rows ?? []).map((row: MarkdownCell[]) => makeRow(row, 'tableCell')),
    ]);
  },
  renderMarkdown(node, helpers) {
    const [header, ...rows] = node.content ?? [];
    const row = (value: typeof header) =>
      `| ${(value?.content ?? []).map(cell => helpers.renderChildren(cell.content ?? []).trim()).join(' | ')} |`;
    const rules = (header?.content ?? []).map(cell => {
      switch (cell.attrs?.align) {
        case 'left': return ':---';
        case 'center': return ':---:';
        case 'right': return '---:';
        default: return '---';
      }
    });
    return [row(header), `| ${rules.join(' | ')} |`, ...rows.map(row)].join('\n');
  },
});
const PolicyTableHeader = TableHeader.extend({
  addAttributes() { return {...this.parent?.(), align: cellAlignment}; },
});
const PolicyTableCell = TableCell.extend({
  addAttributes() { return {...this.parent?.(), align: cellAlignment}; },
});

const taskTokenizer = TaskList.config.markdownTokenizer!;
const PolicyTaskList = TaskList.extend({
  markdownTokenizer: {
    ...taskTokenizer,
    tokenize(...[source, tokens, lexer]: Parameters<typeof taskTokenizer.tokenize>) {
      // The upstream tokenizer trims its consumed text, including leading blank lines.
      const prefix = /^\n+/.exec(source)?.[0] ?? '';
      const token = taskTokenizer.tokenize(source.slice(prefix.length), tokens, lexer);
      if (token) token.raw = prefix + token.raw;
      return token;
    },
  },
});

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

export const editorExtensions = [
  PolicyStarterKit.configure({link: {openOnClick: false, autolink: false, linkOnPaste: false}}),
  PolicyTaskList, TaskItem.configure({nested: true}),
  PolicyTable, PolicyTableHeader, PolicyTableCell, TableRow, ImageReference, Markdown,
];
