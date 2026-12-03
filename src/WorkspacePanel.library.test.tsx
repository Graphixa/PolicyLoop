// @vitest-environment jsdom
import React, { useState } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { flushSync } from 'react-dom';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { AppView } from './shell';

const invokeMock = vi.fn();
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invokeMock(...args) }));

const { WorkspacePanel } = await import('./WorkspacePanel');

type Entry = { path: string; title: string; id: string | null; duplicate_id: boolean };

function Harness() {
  const [view, setView] = useState<AppView>('welcome');
  return (
    <WorkspacePanel
      view={view}
      documentPane="edit"
      onDocumentPane={() => {}}
      onNavigate={setView}
      onSessionChange={() => {}}
      onRead={() => {}}
      onSaved={() => {}}
      onBusy={() => {}}
      disabled={false}
      buffer=""
      dirty={false}
    />
  );
}

describe('WorkspacePanel library', () => {
  const roots: { root: Root; host: HTMLElement }[] = [];
  let entries: Entry[] = [];

  beforeEach(() => {
    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'open_workspace') return 'Synthetic Physio';
      if (command === 'list_documents') return entries;
      return [];
    });
  });

  afterEach(() => {
    for (const entry of roots.splice(0)) {
      entry.root.unmount();
      entry.host.remove();
    }
    invokeMock.mockReset();
  });

  async function openLibrary(documents: Entry[]) {
    entries = documents;
    const host = document.createElement('div');
    document.body.appendChild(host);
    const root = createRoot(host);
    roots.push({ root, host });
    flushSync(() => root.render(<Harness />));

    const setValue = (input: HTMLInputElement, value: string) => {
      flushSync(() => {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(input, value);
        input.dispatchEvent(new Event('input', { bubbles: true }));
      });
    };
    const [source, staff] = Array.from(host.querySelectorAll<HTMLInputElement>('.folder-row input'));
    setValue(source, 'D:\\Clinic\\private');
    setValue(staff, 'D:\\Clinic\\staff');
    host.querySelector<HTMLButtonElement>('button.btn-primary')!.click();
    await vi.waitFor(() => expect(host.querySelector('.view-library')).not.toBeNull());
    await vi.waitFor(() => expect(host.querySelector('.library-tools')).not.toBeNull());
    return host;
  }

  const sample: Entry[] = [
    { path: 'infection-control/hand-hygiene.md', title: 'Hand hygiene', id: 'POL-001', duplicate_id: false },
    { path: 'workplace/incident-reporting.md', title: 'Incident reporting', id: 'POL-003', duplicate_id: true },
  ];

  it('lists documents before the setup tools and keeps the tools collapsed when documents exist', async () => {
    const host = await openLibrary(sample);
    await vi.waitFor(() => expect(host.querySelectorAll('.library-table tbody tr')).toHaveLength(2));
    const table = host.querySelector('.library-table')!;
    const tools = host.querySelector<HTMLDetailsElement>('.library-tools')!;
    expect(table.compareDocumentPosition(tools) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(tools.open).toBe(false);
    expect(tools.querySelector('summary')?.textContent).toContain('New documents');
  });

  it('flags a duplicate ID and gives rows a secondary Open action, leaving one primary action in the tools', async () => {
    const host = await openLibrary(sample);
    await vi.waitFor(() => expect(host.querySelectorAll('.library-table tbody tr')).toHaveLength(2));
    const rows = host.querySelectorAll('.library-table tbody tr');
    expect(rows[1].classList.contains('has-warning')).toBe(true);
    expect(rows[1].textContent).toContain('Duplicate ID');
    for (const row of rows) {
      expect(row.querySelector('button')?.classList.contains('btn-secondary')).toBe(true);
    }
    expect(host.querySelectorAll('.view-library button.btn-primary')).toHaveLength(1);
  });

  it('opens the tools and explains what to do when the library is empty', async () => {
    const host = await openLibrary([]);
    expect(host.querySelector<HTMLDetailsElement>('.library-tools')!.open).toBe(true);
    expect(host.querySelector('.empty-state')?.textContent).toContain('No documents yet');
  });
});
