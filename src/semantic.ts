// Renderer-neutral subset for Phase 0. Reject rather than flatten unknown nodes.
import { isDocumentLink, isImageReference } from './format';

type TextRun = { text: string; bold: boolean; italic: boolean; strike?: true; code?: true; link?: string };
type InlineContent = { text: string; runs?: TextRun[] };
export type Block =
  | { type: 'image'; path: string; alt: string }
  | (({ type: 'heading'; level: number } | { type: 'paragraph' }) & InlineContent)
  | { type: 'code'; language: string | null; text: string }
  | { type: 'table'; alignments: string[]; headers: Block[]; rows: Block[][] }
  | { type: 'list'; start: number | null; items: Block[][]; checks?: boolean[] };
export type SemanticDocument = { title: string; blocks: Block[] };
type Node = { type?: string; attrs?: Record<string, unknown>; text?: string; marks?: {type?: string; attrs?: Record<string, unknown>}[]; content?: Node[] };
export function toSemantic(title: string, root: Node): SemanticDocument {
  if (root.type !== 'doc') throw new Error('Expected document root');
  return { title, blocks: (root.content ?? []).map(toBlock) };
}

function toBlock(node: Node): Block {
  if (node.type === 'image') {
    const {path, alt} = node.attrs ?? {};
    if (typeof path !== 'string' || typeof alt !== 'string' || !isImageReference(path, alt)) {
      throw new Error('Unsupported image reference');
    }
    return {type: 'image', path, alt};
  }
  if (node.type === 'table') {
    const [header, ...rows] = node.content ?? [];
    const headings = header?.content ?? [];
    if (!headings.length) throw new Error('Missing table header');
    const alignments = headings.map(cell => {
      const align = cell.attrs?.align ?? 'default';
      if (typeof align !== 'string' || !['default', 'left', 'center', 'right'].includes(align)) {
        throw new Error('Unsupported table alignment');
      }
      return align;
    });
    const cells = (row: Node, type: string) => {
      if (row.type !== 'tableRow' || row.content?.length !== headings.length) {
        throw new Error('Unsupported table shape');
      }
      return row.content.map((cell, index) => {
        if (cell.type !== type || cell.content?.length !== 1 || cell.content[0].type !== 'paragraph'
          || (cell.attrs?.colspan ?? 1) !== 1 || (cell.attrs?.rowspan ?? 1) !== 1
          || (cell.attrs?.align ?? 'default') !== alignments[index]) {
          throw new Error('Unsupported table cell');
        }
        return toBlock(cell.content[0]);
      });
    };
    return {type:'table', alignments, headers: cells(header, 'tableHeader'), rows: rows.map(row => cells(row, 'tableCell'))};
  }
  if (node.type === 'codeBlock') {
    const language = node.attrs?.language || null;
    if (language !== null && (typeof language !== 'string' || !/^[A-Za-z0-9_-]+$/.test(language))) {
      throw new Error('Unsupported code fence info string');
    }
    const text = (node.content ?? []).map(child => {
      if (child.type !== 'text' || child.marks?.length || typeof child.text !== 'string') {
        throw new Error('Unsupported code block content');
      }
      return child.text;
    }).join('');
    return {type:'code', language, text};
  }
  if (node.type === 'bulletList' || node.type === 'orderedList' || node.type === 'taskList') {
    const start = node.type === 'orderedList' ? (node.attrs?.start ?? 1) : null;
    if (start !== null && (typeof start !== 'number' || !Number.isSafeInteger(start) || start < 0)) {
      throw new Error('Unsupported list start');
    }
    const task = node.type === 'taskList';
    const checks: boolean[] = [];
    const items = (node.content ?? []).map(item => {
      if (item.type !== (task ? 'taskItem' : 'listItem') || item.content?.[0]?.type !== 'paragraph' || !item.content[0].content?.length) {
        throw new Error('Unsupported empty or non-paragraph list item');
      }
      if (task) {
        if (typeof item.attrs?.checked !== 'boolean') throw new Error('Missing task state');
        checks.push(item.attrs.checked);
      }
      return item.content.map(toBlock);
    });
    return {type:'list', start, items, ...(task ? {checks} : {})};
  }
  const runs: TextRun[] = (node.content ?? []).map(child => {
    const marks = child.marks ?? [];
    if (child.type !== 'text' || typeof child.text !== 'string' || marks.some(mark => !['bold', 'italic', 'strike', 'code', 'link'].includes(mark.type ?? ''))) throw new Error('Unsupported inline node');
    const link = marks.find(mark => mark.type === 'link')?.attrs?.href;
    if (marks.some(mark => mark.type === 'link') && (marks.length !== 1 || typeof link !== 'string' || !isDocumentLink(link))) {
      throw new Error('Unsupported document link');
    }
    return {
      text: child.text.replace(/\r?\n/g, ' '),
      bold: marks.some(mark => mark.type === 'bold'),
      italic: marks.some(mark => mark.type === 'italic'),
      ...(marks.some(mark => mark.type === 'strike') ? {strike: true} : {}),
      ...(marks.some(mark => mark.type === 'code') ? {code: true} : {}),
      ...(typeof link === 'string' ? {link} : {}),
    };
  });
  const text = runs.map(run => run.text).join('');
  const inline = runs.some(run => run.bold || run.italic || run.strike || run.code || run.link) ? {text, runs} : {text};
  if (node.type === 'paragraph') return {type:'paragraph', ...inline};
  const level = node.attrs?.level;
  if (node.type === 'heading' && typeof level === 'number' && Number.isInteger(level) && level >= 1 && level <= 6) return {type:'heading', level, ...inline};
  throw new Error('Unsupported block: ' + node.type);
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
