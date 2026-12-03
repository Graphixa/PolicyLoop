// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));

import { App } from './App';
import { FakeBackend, sampleSource } from './fakeBackend';
import type { DocState } from './types';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const states: DocState[] = ['draft', 'awaiting_approval', 'approved', 'published'];
const dates = ['2026-10-15', '2026-12-10', '2027-06-01', null];

function build250Workspace(): FakeBackend {
  const api = new FakeBackend({ today: '2026-12-02' });
  api.collections_ = [
    { id: 'clinical', schema: { name: 'Clinical care', required_metadata: [], review_interval_months: 12 } },
    { id: 'admin', schema: { name: 'Administration', required_metadata: [], review_interval_months: 24 } },
    { id: 'safety', schema: { name: 'Work health and safety', required_metadata: [], review_interval_months: 12 } },
  ];
  for (let i = 1; i <= 250; i += 1) {
    const col = api.collections_[i % api.collections_.length].id;
    const state = states[i % states.length];
    const review = dates[i % dates.length];
    const id = `SYN-${String(i).padStart(3, '0')}`;
    const title = `Synthetic policy ${String(i).padStart(3, '0')} ${col}`;
    const body = `## Purpose\n\nSynthetic policy number ${i} for performance testing.\n\n## Scope\n\nApplies to ${col}.\n`;
    api.seed(`doc-${i}.md`, sampleSource(id, title, col, review, body, `Owner ${i % 10}`), state);
  }
  return api;
}

describe('250-document performance (UX-07)', () => {
  let host: HTMLDivElement;
  let root: Root;

  beforeEach(() => {
    host = document.createElement('div');
    document.body.append(host);
    localStorage.clear();
  });

  afterEach(() => {
    act(() => root.unmount());
    host.remove();
  });

  it('queries, renders Home and Library, filters and sorts 250 documents smoothly', async () => {
    const api = build250Workspace();
    await api.openWorkspace('D:\\Private', 'D:\\Staff');

    const tSummaries0 = performance.now();
    const sums = await api.summaries('2026-12-02');
    const pubs = await api.published('2026-12-02');
    const summariesMs = performance.now() - tSummaries0;
    expect(sums).toHaveLength(250);
    expect(pubs.length).toBeGreaterThan(50);

    root = createRoot(host);
    const tHome0 = performance.now();
    await act(async () => {
      root.render(<App api={api} />);
      await new Promise((r) => setTimeout(r, 30));
    });
    const homeMs = performance.now() - tHome0;
    expect(host.textContent).toContain('250 documents');

    const libBtn = Array.from(host.querySelectorAll('button')).find((b) => b.textContent?.trim() === 'Library')!;
    const tLib0 = performance.now();
    await act(async () => libBtn.click());
    const libraryMs = performance.now() - tLib0;
    expect(host.querySelectorAll('tbody tr')).toHaveLength(250);

    const search = host.querySelector<HTMLInputElement>('input[type="search"]')!;
    const tFilter0 = performance.now();
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(search, 'SYN-042');
      search.dispatchEvent(new Event('input', { bubbles: true }));
    });
    const filterMs = performance.now() - tFilter0;
    expect(host.querySelectorAll('tbody tr')).toHaveLength(1);

    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(search, '');
      search.dispatchEvent(new Event('input', { bubbles: true }));
    });
    const titleSortBtn = Array.from(host.querySelectorAll('button')).find((b) => b.textContent?.includes('Title'))!;
    const tSort0 = performance.now();
    await act(async () => titleSortBtn.click());
    const sortMs = performance.now() - tSort0;
    expect(host.querySelectorAll('tbody tr')).toHaveLength(250);

    console.info(
      `[PERF 250 docs] summaries+published=${summariesMs.toFixed(1)}ms home=${homeMs.toFixed(1)}ms library=${libraryMs.toFixed(1)}ms filter=${filterMs.toFixed(1)}ms sort=${sortMs.toFixed(1)}ms`,
    );

    expect(summariesMs).toBeLessThan(1000);
    expect(libraryMs).toBeLessThan(2000);
    expect(filterMs).toBeLessThan(500);
    expect(sortMs).toBeLessThan(1000);
  });
});
