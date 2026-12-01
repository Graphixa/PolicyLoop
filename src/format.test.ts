import { describe, expect, it } from 'vitest';
import { splitSource, joinSource, visualEligibility } from './format';
import unsupported from '../tests/fixtures/unsupported-markdown.json';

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
  it.each(unsupported)('keeps $name in source mode without changing the body', ({ body }) => {
    expect(visualEligibility(body)).toBe(false);
    expect(joinSource(splitSource(body))).toBe(body);
  });
  it('keeps bare autolinks in source mode', () => {
    expect(visualEligibility('Visit (WWW.example.com).')).toBe(false);
    expect(visualEligibility('See example.com in the glossary.')).toBe(true);
  });
  it('keeps empty numbered list items in source mode', () => {
    const body = '3. Review the request\n4.';
    expect(visualEligibility(body)).toBe(false);
    expect(joinSource(splitSource(body))).toBe(body);
  });
  it('keeps empty task items in source mode', () => {
    expect(visualEligibility('- [x]')).toBe(false);
  });
  it('admits rectangular tables and gates unbounded data rows', () => {
    expect(visualEligibility('| Role | Duty |\n| --- | --- |\n| Staff | Review |')).toBe(true);
    expect(visualEligibility('| Role | Duty |\n| --- | --- |\nStaff | Review')).toBe(false);
  });
});
