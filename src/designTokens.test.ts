import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const read = (path: string) => readFileSync(new URL(path, import.meta.url), 'utf8');
const designMd = read('../docs/DESIGN.md');
const packageJson = read('../package.json');
const styleCss = read('./tokens.css');
const mainTsx = read('./main.tsx');

function designColours(): Record<string, string> {
  const match = designMd.match(/^---\r?\n([\s\S]*?)\r?\n---/);
  if (!match) throw new Error('docs/DESIGN.md has no YAML frontmatter');
  return (parse(match[1]) as { colors: Record<string, string> }).colors;
}

function cssColours(): Record<string, string> {
  const root = styleCss.match(/:root\s*\{([\s\S]*?)\n\}/);
  if (!root) throw new Error('src/tokens.css has no :root block');
  const tokens: Record<string, string> = {};
  for (const [, name, value] of root[1].matchAll(/--([a-z-]+):\s*(#[0-9a-fA-F]{6})\s*;/g)) tokens[name] = value.toLowerCase();
  return tokens;
}

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5]
    .map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

describe('design tokens', () => {
  const design = designColours();
  const css = cssColours();

  it('keeps docs/DESIGN.md and src/tokens.css colour tokens identical', () => {
    const normalised = Object.fromEntries(Object.entries(design).map(([k, v]) => [k, v.toLowerCase()]));
    expect(css).toEqual(normalised);
  });

  // Text floors are WCAG AA body text (4.5:1).
  const text: [string, string[]][] = [
    ['ink', ['canvas-app', 'canvas-nav', 'canvas-doc', 'surface', 'brand-tint']],
    ['ink-muted', ['canvas-app', 'canvas-nav', 'canvas-doc', 'surface', 'brand-tint']],
    ['brand', ['canvas-app', 'canvas-nav', 'surface', 'brand-tint']],
    ['brand-strong', ['canvas-app', 'canvas-nav', 'canvas-doc', 'surface', 'brand-tint']],
    ['surface', ['brand', 'brand-strong']],
    ['brand-tint', ['brand', 'brand-strong']],
    ['accent-ink', ['canvas-app', 'canvas-nav', 'canvas-doc', 'surface', 'accent-tint']],
    ['danger', ['canvas-app', 'canvas-nav', 'surface', 'danger-tint']],
    ['success', ['canvas-app', 'canvas-nav', 'surface', 'success-tint']],
  ];
  for (const [fg, backgrounds] of text) {
    for (const bg of backgrounds) {
      it(`text ${fg} on ${bg} is at least 4.5:1`, () => {
        expect(contrast(css[fg], css[bg])).toBeGreaterThanOrEqual(4.5);
      });
    }
  }

  // Control borders and status graphics are non-text UI (WCAG 1.4.11, 3:1).
  const graphics: [string, string[]][] = [
    ['border-strong', ['canvas-app', 'canvas-nav', 'canvas-doc', 'surface']],
    ['accent', ['canvas-app', 'canvas-nav', 'surface']],
    ['brand', ['canvas-app', 'canvas-nav', 'surface']],
  ];
  for (const [fg, backgrounds] of graphics) {
    for (const bg of backgrounds) {
      it(`graphic ${fg} on ${bg} is at least 3:1`, () => {
        expect(contrast(css[fg], css[bg])).toBeGreaterThanOrEqual(3);
      });
    }
  }
});

describe('typography', () => {
  it('leads with the self-hosted faces and bundles them at pinned versions', () => {
    expect(styleCss).toMatch(/--font-ui:\s*"Figtree Variable"/);
    expect(styleCss).toMatch(/--font-doc:\s*"Source Serif 4 Variable"/);

    const pkg = JSON.parse(packageJson) as { dependencies: Record<string, string> };
    for (const name of ['@fontsource-variable/figtree', '@fontsource-variable/source-serif-4']) {
      expect(pkg.dependencies[name]).toMatch(/^\d+\.\d+\.\d+$/);
    }

    expect(mainTsx).toContain("'@fontsource-variable/figtree/wght.css'");
    expect(mainTsx).toContain("'@fontsource-variable/source-serif-4/wght.css'");
  });

  it('declares the same typefaces in docs/DESIGN.md', () => {
    expect(designMd).toContain('Figtree Variable');
    expect(designMd).toContain('Source Serif 4 Variable');
  });
});
