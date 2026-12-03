// @vitest-environment jsdom
import React from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { flushSync } from 'react-dom';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

const { WorkspacePanel } = await import('./WorkspacePanel');

describe('WorkspacePanel welcome', () => {
  const roots: { root: Root; host: HTMLElement }[] = [];
  afterEach(() => {
    for (const entry of roots.splice(0)) {
      entry.root.unmount();
      entry.host.remove();
    }
  });

  function mountWelcome() {
    const host = document.createElement('div');
    document.body.appendChild(host);
    const root = createRoot(host);
    roots.push({ root, host });
    flushSync(() =>
      root.render(
        <WorkspacePanel
          view="welcome"
          documentPane="edit"
          onDocumentPane={() => {}}
          onNavigate={() => {}}
          onSessionChange={() => {}}
          onRead={() => {}}
          onSaved={() => {}}
          onBusy={() => {}}
          disabled={false}
          buffer=""
          dirty={false}
        />,
      ),
    );
    return host;
  }

  it('shows example paths with single backslashes', () => {
    const host = mountWelcome();
    const placeholders = Array.from(host.querySelectorAll('input')).map((i) => i.getAttribute('placeholder'));
    expect(placeholders).toContain('C:\\Policies\\source');
    expect(placeholders).toContain('C:\\Policies\\staff');
  });

  it('separates the private source from the staff output and says who can see each', () => {
    const host = mountWelcome();
    const zones = Array.from(host.querySelectorAll('.path-zone'));
    expect(zones).toHaveLength(2);
    expect(zones[0].textContent).toContain('Never visible to staff');
    expect(zones[1].textContent).toContain('Staff read this folder');
    expect(host.querySelector('.path-bridge')?.textContent).toContain('Approved only');
    expect(host.querySelectorAll('.path-zone svg[aria-hidden="true"]')).toHaveLength(2);
  });

  it('offers exactly one primary action', () => {
    const host = mountWelcome();
    const primaries = host.querySelectorAll('button.btn-primary');
    expect(primaries).toHaveLength(1);
    expect(primaries[0].textContent).toBe('Open workspace');
  });

  it('explains why Open workspace is unavailable until both folders are chosen', () => {
    const host = mountWelcome();
    expect((host.querySelector('button.btn-primary') as HTMLButtonElement).disabled).toBe(true);
    expect(host.querySelector('.cta-row')?.textContent).toContain('Choose both folders to continue.');
  });
});
