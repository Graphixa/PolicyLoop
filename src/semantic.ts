// Renderer-neutral subset for Phase 0. Reject rather than flatten unknown nodes.
type TextRun = { text: string; bold: boolean; italic: boolean };
type InlineContent = { text: string; runs?: TextRun[] };
export type Block =
  | (({ type: 'heading'; level: number } | { type: 'paragraph' }) & InlineContent)
  | { type: 'list'; start: number | null; items: Block[][] };
export type SemanticDocument = { title: string; blocks: Block[] };
type Node = { type?: string; attrs?: Record<string, unknown>; text?: string; marks?: {type?: string}[]; content?: Node[] };
export function toSemantic(title: string, root: Node): SemanticDocument {
  if (root.type !== 'doc') throw new Error('Expected document root');
  return { title, blocks: (root.content ?? []).map(toBlock) };
}

function toBlock(node: Node): Block {
  if (node.type === 'bulletList' || node.type === 'orderedList') {
    const start = node.type === 'orderedList' ? (node.attrs?.start ?? 1) : null;
    if (start !== null && (typeof start !== 'number' || !Number.isSafeInteger(start) || start < 0)) {
      throw new Error('Unsupported list start');
    }
    const items = (node.content ?? []).map(item => {
      if (item.type !== 'listItem' || item.content?.[0]?.type !== 'paragraph' || !item.content[0].content?.length) {
        throw new Error('Unsupported empty or non-paragraph list item');
      }
      return item.content.map(toBlock);
    });
    return {type:'list', start, items};
  }
  const runs = (node.content ?? []).map(child => {
    const marks = child.marks ?? [];
    if (child.type !== 'text' || typeof child.text !== 'string' || marks.some(mark => mark.type !== 'bold' && mark.type !== 'italic')) throw new Error('Unsupported inline node');
    return {
      text: child.text,
      bold: marks.some(mark => mark.type === 'bold'),
      italic: marks.some(mark => mark.type === 'italic'),
    };
  });
  const text = runs.map(run => run.text).join('');
  const inline = runs.some(run => run.bold || run.italic) ? {text, runs} : {text};
  if (node.type === 'paragraph') return {type:'paragraph', ...inline};
  const level = node.attrs?.level;
  if (node.type === 'heading' && typeof level === 'number' && Number.isInteger(level) && level >= 1 && level <= 6) return {type:'heading', level, ...inline};
  throw new Error('Unsupported block: ' + node.type);
}
