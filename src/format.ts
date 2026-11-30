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

// Gate the spike subset before handing source to the editor codec.
export function visualEligibility(body: string): boolean {
  let inFence = false;
  return body.split(/\r?\n/).every(raw => {
    if (inFence) {
      if (raw === '```') {
        inFence = false;
        return true;
      }
      return !/^ {0,3}```/.test(raw)
        && !/www\.|@|:\/\//i.test(raw)
        && !/^\s*(?::::|\{\{include:)/.test(raw);
    }
    if (/^```[A-Za-z0-9_-]*$/.test(raw)) {
      inFence = true;
      return true;
    }
    if (/^ *(?:(?:- *){3,}|(?:\* *){3,})$/.test(raw)) return false;
    const item = /^ {0,3}[-*] ([^\s#].*)$/.exec(raw);
    const line = item?.[1] ?? raw;
    const plain = line.replace(/(?<!`)`[^`\s](?:[^`]*[^`\s])?`(?!`)/g, 'x').replace(/~~([^~]+)~~/g, '$1');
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
