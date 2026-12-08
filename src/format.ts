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

// Narrow rich subset: canonical emphasis, strong, nested strong/emphasis, strike, code and simple links.
// Plain-text paste continues to use visualEligibility, not this gate.
const richAtom=String.raw`[\p{L}\p{N}](?:[\p{L}\p{N} .,;:!?()'’–—-]*[\p{L}\p{N}])?`;
function stripRichMarks(body:string):string{
 let previous='';
 let current=body;
 while(current!==previous){
  previous=current;
  current=current
   .replace(new RegExp(String.raw`(?<!\*)\*\*\*(${richAtom})\*\*\*(?!\*)`,'gu'),'$1')
   .replace(new RegExp(String.raw`(?<!\*)\*\*((?:${richAtom}|(?<!\*)\*(${richAtom})\*(?!\*))+)\*\*(?!\*)`,'gu'),'$1')
   .replace(new RegExp(String.raw`(?<!\*)\*((?:${richAtom}|(?<!\*)\*\*(${richAtom})\*\*(?!\*))+)\*(?!\*)`,'gu'),'$1')
   .replace(new RegExp(String.raw`(?<!~)~~(${richAtom})~~(?!~)`,'gu'),'$1')
   .replace(/`([\p{L}\p{N}][\p{L}\p{N} ._/-]*)`/gu,'$1')
   .replace(new RegExp(String.raw`\[(${richAtom})\]\((https?:\/\/[^\s)"<>]+|mailto:[^\s)"<>]+)(?:\s+"[^"\n]*")?\)`,'gu'),'$1');
 }
 return current;
}
export function richVisualEligibility(body:string):boolean {
 const unmarked=stripRichMarks(body);
 // Visual mode stays tight-only. Nested indent must sit between parent marker end and content column
 // (covers CommonMark content-column nests and Tiptap's two-space nests under ordered items).
 type Frame={itemIndent:number;contentCol:number};
 const stack:Frame[]=[];
 return unmarked.split(/\r?\n/).every(line => {
   const item = /^( {0,24})(- |[1-9]\d{0,5}\. )(.+)$/.exec(line);
   if (!item){stack.length=0;return visualEligibility(line);}
   const indent=item[1].length;
   while(stack.length&&indent<=stack[stack.length-1].itemIndent)stack.pop();
   if(indent!==0){
    if(!stack.length)return false;
    const parent=stack[stack.length-1];
    if(indent<parent.itemIndent+2||indent>parent.contentCol)return false;
   }
   if(!visualEligibility(item[3])||item[3].startsWith('#'))return false;
   stack.push({itemIndent:indent,contentCol:indent+item[2].length});
   return true;
 });
}
