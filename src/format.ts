import { marked, type Token, type Tokens } from 'marked';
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

// Use the editor's Markdown lexer to distinguish text from unsupported structures.
// Byte/model checks in roundtrip.ts remain the final guard before applying any edit.
function eligible(body: string, rich: boolean): boolean {
  if (body.length > 4 * 1024 * 1024 || /^\s*(?:::|\{\{include:)/m.test(body)) return false;
  if (/^\s*\|/m.test(body) || /&(?:#\d+|#x[0-9a-f]+|[a-z]+);/i.test(body)) return false;
  function visit(tokens: Token[], depth: number, inline = false): boolean {
    if (depth > 16) return false;
    return tokens.every(token => {
      switch (token.type) {
        case 'space': return true;
        case 'heading':
          return /^#{1,6}\s+\S/.test(token.raw) && visit(token.tokens ?? [], depth + 1, true);
        case 'paragraph':
          return visit(token.tokens ?? [], depth + 1, true);
        case 'text':
          if (token.tokens) return visit(token.tokens ?? [], depth + 1, true);
          // Unmatched formatting delimiters remain source-only until their escaping is proven.
          return !/[*_`~]/.test(token.text);
        case 'escape': return rich;
        case 'strong': case 'em': case 'del':
          return rich && visit(token.tokens ?? [], depth + 1, true);
        case 'codespan': return rich;
        case 'link':
          return rich && /^(https?:\/\/[^\s<>]+|mailto:[^\s<>]+)$/.test(token.href)
            && !token.title && visit(token.tokens ?? [], depth + 1, true);
        case 'list':
          return rich && !inline && (token as Tokens.List).items.every(item => {
            let nested = false;
            return !item.task && item.tokens.every(child => {
              if (!['text', 'paragraph', 'space', 'list'].includes(child.type)) return false;
              if (child.type === 'list') nested = true;
              else if (nested && child.type !== 'space') return false;
              return visit([child], depth + 1);
            });
          });
        default: return false;
      }
    });
  }
  const tokens = marked.lexer(body, { gfm: true });
  return Object.keys(tokens.links).length === 0 && visit(tokens, 0);
}

export function visualEligibility(body: string): boolean { return eligible(body, false); }
export function richVisualEligibility(body: string): boolean { return eligible(body, true); }
