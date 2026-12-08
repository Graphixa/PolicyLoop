// Check local links and fence balance in active documentation. Archives retain historical links.
import { readFileSync, readdirSync, existsSync, statSync } from 'node:fs';
import { resolve, dirname, join } from 'node:path';
const root = resolve(import.meta.dirname, '..');
const files = ['README.md', 'AGENTS.md', 'CONTRIBUTING.md', 'user_stories.md'];
function walk(dir) {
  for (const e of readdirSync(join(root, dir), { withFileTypes: true })) {
    if (e.name === 'archive') continue;
    const name = join(dir, e.name);
    if (e.isDirectory()) walk(name);
    else if (e.name.endsWith('.md')) files.push(name);
  }
}
walk('docs');
const errors = [];
let checked = 0;
for (const name of files) {
  const source = readFileSync(join(root, name), 'utf8');
  let fence = null;
  const prose = [];
  for (const line of source.split(/\r?\n/)) {
    const match = /^\s*(`{3,}|~{3,})/.exec(line);
    if (match) {
      if (!fence) fence = match[1];
      else if (match[1][0] === fence[0] && match[1].length >= fence.length) fence = null;
      continue;
    }
    if (!fence) prose.push(line);
  }
  if (fence) errors.push(`${name}: unclosed Markdown fence`);
  for (const [, target] of prose.join('\n').matchAll(/\[[^\]]*\]\(([^\s)]+)(?:\s+"[^"]*")?\)/g)) {
    const path = target.replace(/^<|>$/g, '').split('#')[0];
    if (!path || /^[a-z][a-z\d+.-]*:|^\/\//i.test(path)) continue;
    checked++;
    const resolved = resolve(root, dirname(name), decodeURIComponent(path));
    if (!existsSync(resolved) || !statSync(resolved).isFile()) errors.push(`${name}: missing ${target}`);
  }
}
if (errors.length) { console.error(errors.join('\n')); process.exitCode = 1; }
else console.log(`Checked ${checked} local links and fence balance in ${files.length} active documents.`);
