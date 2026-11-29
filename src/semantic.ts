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
