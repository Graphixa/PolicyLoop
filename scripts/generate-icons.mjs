import { execFileSync } from 'node:child_process';
import { mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

// Original PolicyLoop vector mark: brand-teal (#245b59 / #1a4543) rounded square
// with a white continuous governance-loop arrow.
// Geometry: circle centered at (516, 542), radius 224, sweeping clockwise from 22 deg
// (723.7, 625.9) around bottom/left/top to -90 deg (516, 318), where the arrowhead points right.
const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
  <defs>
    <linearGradient id="pl-teal" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#286562"/>
      <stop offset="55%" stop-color="#245b59"/>
      <stop offset="100%" stop-color="#1a4543"/>
    </linearGradient>
  </defs>
  <rect x="64" y="64" width="896" height="896" rx="196" fill="url(#pl-teal)" stroke="#1a4543" stroke-width="8"/>
  <path d="M723.7 625.9 A224 224 0 1 1 516 318" fill="none" stroke="#ffffff" stroke-width="104" stroke-linecap="round"/>
  <path d="M514 210 L698 318 L514 426 Z" fill="#ffffff" stroke="#ffffff" stroke-width="26" stroke-linejoin="round"/>
</svg>
`;

const iconsDir = resolve('src-tauri/icons');
mkdirSync(iconsDir, { recursive: true });
const svgPath = join(iconsDir, 'icon.svg');
writeFileSync(svgPath, svg, 'utf8');

const tauriEntry = resolve('node_modules/@tauri-apps/cli/tauri.js');
execFileSync(process.execPath, [tauriEntry, 'icon', svgPath, '-o', iconsDir], { stdio: 'inherit' });

const keep = new Set([
  'icon.svg',
  '32x32.png',
  '64x64.png',
  '128x128.png',
  '128x128@2x.png',
  'icon.png',
  'icon.ico',
  'icon.icns',
]);

for (const entry of readdirSync(iconsDir)) {
  if (!keep.has(entry)) {
    rmSync(join(iconsDir, entry), { recursive: true, force: true });
  }
}
