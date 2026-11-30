import { describe, expect, it } from 'vitest';
import { splitSource, joinSource, visualEligibility } from './format';
describe('source preservation', () => {
  it('retains unknown metadata and CRLF verbatim', () => {
    const source = '---\r\ntitle: Test\r\ncustom: [one, two]\r\n---\r\n## Purpose\r\n';
    expect(joinSource(splitSource(source))).toBe(source);
  });
  it('rejects incomplete frontmatter', () => {
    expect(() => splitSource('---\ntitle: Test')).toThrow();
  });
  it('rejects duplicate metadata keys', () => {
    expect(() => splitSource('---\ntitle: A\ntitle: B\n---\n')).toThrow();
  });
  it('gates unsupported structures', () => {
    for (const body of ['| A | B |', '::: warning', '<script>', '![x](a.png)', '- item', '**bold**', '    code']) expect(visualEligibility(body), body).toBe(false);
    expect(visualEligibility('## Purpose\n\nA simple policy.')).toBe(true);
  });
  it('keeps bare autolinks in source mode', () => {
    expect(visualEligibility('Visit (WWW.example.com).')).toBe(false);
    expect(visualEligibility('See example.com in the glossary.')).toBe(true);
  });
});
