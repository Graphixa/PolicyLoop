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

export function isDocumentLink(path: string): boolean {
  return path.endsWith('.md') && isRelativePath(path);
}

function isRelativePath(path: string): boolean {
  return path.split('/').every(segment =>
    segment !== '.' && segment !== '..' && /^[A-Za-z0-9._-]+$/.test(segment));
}

export function isImageReference(path: string, alt: string): boolean {
  return path.startsWith('assets/') && /\.(?:png|jpe?g)$/.test(path) && isRelativePath(path)
    && Boolean(alt.trim()) && /^[\p{L}\p{N} .,;:!?()'’–—-]+$/u.test(alt)
    && !/www\./i.test(alt);
}

// Gate the spike subset before handing source to the editor codec.
export function visualEligibility(body: string): boolean {
  if (body.includes('\0')) return false;
  let inFence = false;
  let tableWidth = 0;
  const listParents: {column: number; contentColumn: number}[] = [];
  return body.split(/\r?\n/).every((raw, index, lines) => {
    if (inFence) {
      if (raw === '```') {
        inFence = false;
        return true;
      }
      return !/^ {0,3}```/.test(raw)
        && !/www\.|@|:\/\//i.test(raw)
        && !/^\s*(?::::|\{\{include:)/.test(raw);
    }
    if (raw.startsWith('|') && raw.endsWith('|')) {
      const cells = raw.slice(1, -1).split('|').map(cell => cell.trim());
      if (!tableWidth) {
        const rule = lines[index + 1];
        if ((index > 0 && lines[index - 1].trim()) || !rule?.startsWith('|') || !rule.endsWith('|')) return false;
        const rules = rule.slice(1, -1).split('|');
        if (rules.length !== cells.length || rules.some(cell => !/^:?-{3,}:?$/.test(cell.trim()))) return false;
        tableWidth = cells.length;
      }
      return cells.length === tableWidth && cells.every(cell =>
        !/[\\|]/.test(cell) && (cell === '' || /^:?-{3,}:?$/.test(cell) || visualEligibility(cell)));
    }
    if (tableWidth && raw.trim()) return false;
    tableWidth = 0;
    const image = /^!\[([^\[\]]+)\]\(([^()]+)\)$/.exec(raw);
    if (image) {
      listParents.length = 0;
      return (index === 0 || !lines[index - 1].trim())
        && (index === lines.length - 1 || !lines[index + 1].trim())
        && isImageReference(image[2], image[1]);
    }
    if (/^```[A-Za-z0-9_-]*$/.test(raw)) {
      listParents.length = 0;
      inFence = true;
      return true;
    }
    if (/^ *(?:(?:- *){3,}|(?:\* *){3,})$/.test(raw)) return false;
    const item = /^( {0,32})([-*]|\d{1,9}[.)]) (?:\[[ xX]\] )?([^\s#].*)$/.exec(raw);
    if (item) {
      const column = item[1].length;
      while (listParents.length && listParents[listParents.length - 1].column >= column) listParents.pop();
      const parent = listParents[listParents.length - 1];
      if (column >= 4 && parent?.contentColumn !== column) return false;
      listParents.push({column, contentColumn: column + item[2].length + 1});
    } else if (raw.trim()) {
      listParents.length = 0;
    }
    const line = item?.[3] ?? raw;
    const plain = line.replace(/(?<!!)\[([^\[\]*~`]+)\]\(([^()]+)\)/g, (match, label: string, path: string) =>
        isDocumentLink(path) ? label : match)
      .replace(/(?<!`)`[^`\s](?:[^`]*[^`\s])?`(?!`)/g, 'x')
      .replace(/~~([^~]+)~~/g, '$1');
    return /^(?:#{1,6} )?[\p{L}\p{N} .*,;:!?()'’–—-]*$/u.test(plain)
    && !/www\.|@|:\/\//i.test(line)
    && !/^\s*(?:[-+] |\d+[.)](?: |$)| {4}|---+$)/.test(line)
    && !/^\*(?: |$)/.test(line)
    && !/^\s/.test(line)
    && !/^:::/.test(line)
    && !/^-+$/.test(line)
    && !/^#{1,6} $/.test(line)
    && !/ {2,}$/.test(line);
  }) && !inFence;
}

// Narrow rich subset: canonical emphasis, strong and strikethrough spans.
// Plain-text paste continues to use visualEligibility, not this gate.
export function richVisualEligibility(body:string):boolean {
 const plain=body.replace(/(?<!\*)\*\*([\p{L}\p{N}](?:[\p{L}\p{N} .,;:!?()'’–—-]*[\p{L}\p{N}])?)\*\*(?!\*)/gu,'$1')
  .replace(/(?<!\*)\*([\p{L}\p{N}](?:[\p{L}\p{N} .,;:!?()'’–—-]*[\p{L}\p{N}])?)\*(?!\*)/gu,'$1');
 const unmarked=plain.replace(/(?<!~)~~([\p{L}\p{N}](?:[\p{L}\p{N} .,;:!?()'’–—-]*[\p{L}\p{N}])?)~~(?!~)/gu,'$1');
 // Permit only canonical tight list lines. Exact Markdown and model round-trip
 // checks still decide whether a particular list is editable.
 return unmarked.split(/\r?\n/).every(line => {
   const item = /^( {0,24})(?:- |[1-9]\d{0,5}\. )(.+)$/.exec(line);
   // visualEligibility permits asterisks for the broader spike. Rich entry still
   // rejects any mark that the canonical patterns above did not remove.
   const plain = item?.[2] ?? line;
   if (/[*~]/.test(plain)) return false;
   if (!item) return visualEligibility(line);
   return item[1].length % 2 === 0 && visualEligibility(item[2])
     && !item[2].startsWith('#');
 });
}
