// Renderer-neutral subset for Phase 0. Reject rather than flatten unknown nodes.
export type Block = { type: 'heading'; level: number; text: string } | { type: 'paragraph'; text: string };
export type SemanticDocument = { title: string; blocks: Block[] };
type Node = { type?: string; attrs?: Record<string, unknown>; text?: string; marks?: unknown[]; content?: Node[] };
export function toSemantic(title: string, root: Node): SemanticDocument {
  if (root.type !== 'doc') throw new Error('Expected document root');
  return { title, blocks: (root.content ?? []).map(node => {
    const text = (node.content ?? []).map(child => {
      if (child.type !== 'text' || typeof child.text !== 'string' || child.marks?.length) throw new Error('Unsupported inline node');
      return child.text;
    }).join('');
    if (node.type === 'paragraph') return {type:'paragraph', text};
    const level = node.attrs?.level;
    if (node.type === 'heading' && typeof level === 'number' && Number.isInteger(level) && level >= 1 && level <= 6) return {type:'heading', level, text};
    throw new Error('Unsupported block: ' + node.type);
  }) };
}

// Shared tight-list projection. Group IDs follow preorder, matching the native parser.
export type TightListItem = { group: number; start: number | null; depth: number; text: string };
export function toTightListItems(root: Node): TightListItem[] {
  if (root.type !== 'doc') throw new Error('Expected document root');
  const result: TightListItem[] = [];
  let group = 0;
  function visit(list: Node, depth: number): void {
    if (depth > 8 || !['bulletList', 'orderedList'].includes(list.type ?? ''))
      throw new Error('Unsupported list structure');
    const id = ++group;
    const start = list.type === 'orderedList' ? (list.attrs?.start ?? 1) : null;
    if (start !== null && (typeof start !== 'number' || !Number.isSafeInteger(start) || start < 0))
      throw new Error('Invalid ordered list start');
    if (!list.content?.length) throw new Error('Empty list');
    for (const item of list.content) {
      const [paragraph, ...nested] = item.content ?? [];
      if (item.type !== 'listItem' || paragraph?.type !== 'paragraph' || !paragraph.content?.length)
        throw new Error('Unsupported list item');
      const text = paragraph.content.map(child => {
        if (child.type !== 'text' || typeof child.text !== 'string' || child.marks?.length)
          throw new Error('Unsupported list inline');
        return child.text;
      }).join('');
      result.push({group:id, start, depth, text});
      for (const child of nested) visit(child, depth + 1);
    }
  }
  for (const block of root.content ?? []) visit(block, 0);
  return result;
}
