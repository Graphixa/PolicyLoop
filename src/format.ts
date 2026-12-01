import { parseDocument } from 'yaml';

export type SourceDocument = { frontmatter: string; body: string };
export function splitSource(source: string): SourceDocument {
  if (!/^---\r?\n/.test(source)) return { frontmatter: '', body: source };
  const match = /^---\r?\n([\s\S]*?)^---(?:\r?\n|$)/m.exec(source);
  if (!match || match.index !== 0) throw new Error('Unclosed YAML frontmatter');
  const yaml = parseDocument(match[1], { uniqueKeys: true });
  if (yaml.errors.length) throw new Error(yaml.errors.map(e => e.message).join('; '));
  return { frontmatter: match[0], body: source.slice(match[0].length) };
}
export function joinSource(doc: SourceDocument): string {
  return doc.frontmatter + doc.body;
}

// Conservative spike: only simple paragraphs and ATX headings are editable visually.
// Everything else remains editable in source mode until conformance tests exist.
export function visualEligibility(body: string): boolean {
  return body.split(/\r?\n/).every(line =>
    /^(?:#{1,6} )?[\p{L}\p{N} .,;:!?()'’–—-]*$/u.test(line)
    && !/^\s*(?:[-+] |\d+[.)] | {4}|---+$)/.test(line)
    && !/^\s/.test(line)
    && !/^:::/.test(line)
    && !/^(?:-\s*){3,}$/.test(line)
    && !/^-+$/.test(line)
    && !/^#{1,6} $/.test(line)
    && !/ {2,}$/.test(line));
}

// Narrow rich subset: canonical emphasis, strong and strikethrough spans.
// Plain-text paste continues to use visualEligibility, not this gate.
export function richVisualEligibility(body:string):boolean {
 const plain=body.replace(/(?<!\*)\*\*([\p{L}\p{N}](?:[\p{L}\p{N} .,;:!?()'’–—-]*[\p{L}\p{N}])?)\*\*(?!\*)/gu,'$1')
  .replace(/(?<!\*)\*([\p{L}\p{N}](?:[\p{L}\p{N} .,;:!?()'’–—-]*[\p{L}\p{N}])?)\*(?!\*)/gu,'$1');
 const unmarked=plain.replace(/(?<!~)~~([\p{L}\p{N}](?:[\p{L}\p{N} .,;:!?()'’–—-]*[\p{L}\p{N}])?)~~(?!~)/gu,'$1')
  .replace(/`([\p{L}\p{N}][\p{L}\p{N} ._/-]*)`/gu,'$1')
  .replace(/\[([\p{L}\p{N}](?:[\p{L}\p{N} .,;:!?()'’–—-]*[\p{L}\p{N}])?)\]\((https?:\/\/[^\s)"<>]+|[./][^\s)"<>]*)(?:\s+"[^"\n]*")?\)/gu,'$1');
 // Visual mode stays tight-only (Tiptap normalises loose separators). Native loose lists remain source/render supported.
 return unmarked.split(/\r?\n/).every(line => {
   const item = /^( {0,24})(?:- |[1-9]\d{0,5}\. )(.+)$/.exec(line);
   if (!item) return visualEligibility(line);
   return item[1].length % 2 === 0 && visualEligibility(item[2])
     && !item[2].startsWith('#');
 });
}
