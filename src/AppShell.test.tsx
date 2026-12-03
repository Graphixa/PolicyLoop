// @vitest-environment jsdom
import React from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { flushSync } from 'react-dom';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { AppShell } from './AppShell';
import { emptySession, primaryNav } from './shell';

describe('AppShell', () => {
  const roots: { root: Root; host: HTMLElement }[] = [];
  afterEach(() => {
    for (const entry of roots.splice(0)) {
      entry.root.unmount();
      entry.host.remove();
    }
  });

  function mount(node: React.ReactNode) {
    const host = document.createElement('div');
    document.body.appendChild(host);
    const root = createRoot(host);
    roots.push({ root, host });
    flushSync(() => {
      root.render(node);
    });
    return host;
  }

  it('shows brand-first chrome, skip link, and demotes workspace-gated nav when closed', () => {
    const onNavigate = vi.fn();
    const host = mount(
      <AppShell view="welcome" onNavigate={onNavigate} session={emptySession} dirty={false} visual={false}>
        <p>Stage</p>
      </AppShell>,
    );
    expect(host.querySelector('.skip-link')?.getAttribute('href')).toBe('#main-stage');
    expect(host.querySelector('.brand-mark')?.textContent).toBe('PolicyLoop');
    expect(host.textContent).toContain('On this PC');
    expect(host.textContent).toContain('Preview');
    const library = Array.from(host.querySelectorAll('.nav-item')).find((el) => el.textContent === 'Library') as HTMLButtonElement;
    expect(library.disabled).toBe(true);
    const workspace = Array.from(host.querySelectorAll('.nav-item')).find((el) => el.textContent === 'Workspace') as HTMLButtonElement;
    expect(workspace.disabled).toBe(false);
    workspace.click();
    expect(onNavigate).toHaveBeenCalledWith('welcome');
  });

  it('gives every primary nav item a decorative icon and a text label', () => {
    const host = mount(
      <AppShell view="welcome" onNavigate={() => {}} session={{ ...emptySession, name: 'Clinic' }} dirty={false} visual={false}>
        <p>Stage</p>
      </AppShell>,
    );
    const items = Array.from(host.querySelectorAll('.nav-item'));
    expect(items.length).toBe(primaryNav.length);
    for (const item of items) {
      const svg = item.querySelector('svg');
      expect(svg?.getAttribute('aria-hidden')).toBe('true');
      expect(svg?.querySelector('path, rect, circle')).not.toBeNull();
      expect(item.textContent?.trim().length).toBeGreaterThan(0);
    }
  });

  it('quietens the title on the welcome view only, keeping the heading for assistive technology', () => {
    const welcome = mount(
      <AppShell view="welcome" onNavigate={() => {}} session={emptySession} dirty={false} visual={false}>
        <p>Stage</p>
      </AppShell>,
    );
    expect(welcome.querySelector('.context-bar')?.classList.contains('is-quiet')).toBe(true);
    expect(welcome.querySelector('h1.screen-title')?.textContent).toBe('Welcome');

    const library = mount(
      <AppShell view="library" onNavigate={() => {}} session={{ ...emptySession, name: 'Clinic' }} dirty={false} visual={false}>
        <p>Stage</p>
      </AppShell>,
    );
    expect(library.querySelector('.context-bar')?.classList.contains('is-quiet')).toBe(false);
  });

  it('exposes Document nav only when a workspace document is open', () => {
    const host = mount(
      <AppShell
        view="document"
        onNavigate={() => {}}
        session={{
          ...emptySession,
          name: 'Clinic',
          activePath: 'a.md',
          activeId: 'POL-001',
          activeTitle: 'Hand hygiene',
        }}
        dirty={true}
        visual={false}
      >
        <p>Editor</p>
      </AppShell>,
    );
    expect(host.textContent).toContain('Document');
    expect(host.textContent).toContain('Unsaved changes');
    expect(host.querySelector('.screen-title')?.textContent).toBe('Hand hygiene');
    expect(host.querySelector('.skip-link')?.getAttribute('href')).toBe('#document-editor');
  });
});
