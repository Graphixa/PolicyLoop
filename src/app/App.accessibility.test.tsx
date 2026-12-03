// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));

import type { Editor } from '@tiptap/core';
import { App } from './App';
import { FakeBackend, sampleSource } from './fakeBackend';
import type { InterruptedPublication } from './types';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const noRects = () => Object.assign([], { item: () => null });
Range.prototype.getClientRects = noRects as unknown as typeof Range.prototype.getClientRects;
Range.prototype.getBoundingClientRect = () => new DOMRect();
Element.prototype.getClientRects = noRects as unknown as typeof Element.prototype.getClientRects;

const body = '## Purpose\n\nKeep people safe.\n\n## Scope\n\nAll staff.\n';
let host: HTMLDivElement;
let root: Root;

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date(2026, 11, 2, 10, 0));
  host = document.createElement('div');
  document.body.append(host);
  window.confirm = vi.fn(() => true);
  localStorage.clear();
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.useRealTimers();
});

const settle = async (ms = 20) => {
  for (let waited = 0; waited < ms; waited += 25) {
    await act(async () => {
      await new Promise((r) => setTimeout(r, Math.min(25, ms - waited)));
    });
  }
};

async function mount(api: FakeBackend, opened = true) {
  if (opened) await api.openWorkspace('D:\\Private', 'D:\\Staff');
  root = createRoot(host);
  await act(async () => root.render(<App api={api} />));
  await settle();
}

const byText = (text: string, scope: ParentNode = host) =>
  Array.from(scope.querySelectorAll<HTMLElement>('button, [role="tab"]')).find(
    (b) => b.textContent?.trim() === text || b.getAttribute('aria-label') === text,
  );

async function click(text: string, scope: ParentNode = host) {
  const el = byText(text, scope) ?? Array.from(scope.querySelectorAll<HTMLButtonElement>('button')).find((b) => b.textContent?.includes(text));
  if (!el) throw new Error(`No control “${text}”`);
  await act(async () => el.click());
  await settle();
}

function library() {
  const api = new FakeBackend();
  api.seed('draft.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body));
  api.seed('waiting.md', sampleSource('POL-2', 'Client consent', 'clinical', '2026-12-10', body), 'awaiting_approval');
  api.seed('approved.md', sampleSource('POL-3', 'Incident reporting', 'clinical', '2027-05-01', body), 'approved');
  return api;
}

/** Explicit WCAG structural accessibility checks without third-party dependencies. */
function assertAccessibleControls(container: HTMLElement) {
  for (const btn of Array.from(container.querySelectorAll<HTMLButtonElement>('button'))) {
    if (btn.closest('[hidden]')) continue;
    const label = btn.getAttribute('aria-label') || btn.textContent?.trim();
    expect(label, `Button missing accessible name: ${btn.outerHTML}`).toBeTruthy();
  }
  for (const field of Array.from(container.querySelectorAll<HTMLElement>('input, select, textarea'))) {
    if (field.closest('[hidden]')) continue;
    const id = field.getAttribute('id');
    const explicitLabel = id ? Array.from(container.querySelectorAll('label')).find((l) => l.getAttribute('for') === id) : null;
    const wrappingLabel = field.closest('label');
    const hasName =
      Boolean(field.getAttribute('aria-label')) ||
      Boolean(field.getAttribute('aria-labelledby')) ||
      Boolean(explicitLabel?.textContent?.trim()) ||
      Boolean(wrappingLabel?.textContent?.trim());
    expect(hasName, `Form control missing label: ${field.outerHTML}`).toBe(true);
  }
}

describe('accessibility (UX-06)', () => {
  it('provides a skip link to #main on Welcome and inside the workspace even when a document tab is active', async () => {
    const api = library();
    await mount(api, false);
    const welcomeSkip = host.querySelector<HTMLAnchorElement>('a.pl-skip[href="#main"]');
    expect(welcomeSkip).not.toBeNull();
    expect(host.querySelector('#main')?.getAttribute('tabindex')).toBe('-1');
    act(() => root.unmount());

    await mount(api, true);
    const appSkip = host.querySelector<HTMLAnchorElement>('a.pl-skip[href="#main"]');
    expect(appSkip).not.toBeNull();
    expect(host.querySelector('main#main')?.getAttribute('tabindex')).toBe('-1');

    await click('Hand hygiene');
    expect(host.querySelector('main#main')).not.toBeNull();
  });

  it('connects every tab in the tab strip via aria-controls to a matching role=tabpanel', async () => {
    await mount(library());
    await click('Hand hygiene');
    await click('Client consent');

    const tablist = host.querySelector('[role="tablist"][aria-label="Open items"]')!;
    const tabs = Array.from(tablist.querySelectorAll<HTMLElement>('[role="tab"]'));
    expect(tabs).toHaveLength(3);

    for (const tab of tabs) {
      const panelId = tab.getAttribute('aria-controls');
      expect(panelId).toBeTruthy();
      const panel = document.getElementById(panelId!);
      expect(panel).not.toBeNull();
      expect(panel!.getAttribute('role')).toBe('tabpanel');
      expect(panel!.getAttribute('aria-labelledby')).toBe(tab.id);
      const selected = tab.getAttribute('aria-selected') === 'true';
      expect(panel!.hidden).toBe(!selected);
    }
  });

  it('uses aria-live polite on document save status and publish progress/result', async () => {
    await mount(library());
    await click('Hand hygiene');
    const doc = host.querySelector<HTMLElement>('.pl-doc:not([hidden])')!;
    const liveStatus = doc.querySelector('.pl-statusbar [role="status"][aria-live="polite"]');
    expect(liveStatus).not.toBeNull();
    expect(liveStatus!.textContent).toBe('Saved');

    const editor = (doc.querySelector('.tiptap') as HTMLElement & { editor: Editor }).editor;
    await act(async () => {
      editor.chain().focus('end').insertContent(' Updated.').run();
    });
    expect(liveStatus!.textContent).toContain('Unsaved changes');

    await click('Home');
    await click('Incident reporting');
    await click('Publish');
    const dialog = host.querySelector<HTMLElement>('[role="dialog"]')!;
    await click('Publish v1', dialog);
    const publishLive = dialog.querySelector('[role="status"][aria-live="polite"]');
    expect(publishLive).not.toBeNull();
    expect(publishLive!.textContent).toContain('Incident reporting v1 is now live for staff.');
  });

  it('restores focus to the triggering control when closing a dialog and to the next tab when closing a tab', async () => {
    await mount(library());
    const newBtn = byText('New policy')!;
    newBtn.focus();
    expect(document.activeElement).toBe(newBtn);

    await click('New policy');
    const dialog = host.querySelector<HTMLElement>('[role="dialog"]')!;
    expect(dialog.contains(document.activeElement)).toBe(true);
    await click('Cancel', dialog);
    expect(document.activeElement).toBe(newBtn);

    await click('Hand hygiene');
    await click('Client consent');
    const closeConsent = host.querySelector<HTMLButtonElement>('button[aria-label="Close Client consent"]')!;
    closeConsent.focus();
    await act(async () => closeConsent.click());
    await new Promise((r) => requestAnimationFrame(() => r(undefined)));
    await settle();
    expect(document.activeElement?.getAttribute('role')).toBe('tab');
    expect(document.activeElement?.textContent).toContain('Hand hygiene');
  });

  it('maintains accessible labels and names across workspace screens', async () => {
    await mount(library());
    assertAccessibleControls(host);
    for (const nav of ['Library', 'Published', 'Review dates', 'Settings']) {
      await click(nav);
      assertAccessibleControls(host);
    }
    await click('Home');
    await click('Hand hygiene');
    assertAccessibleControls(host);
  });
});

describe('keyboard shortcuts and dialog focus traps', () => {
  it('supports Ctrl+N to open New Policy and blocks tab shortcuts while a dialog is open', async () => {
    await mount(library());
    await click('Hand hygiene');
    await act(async () => {
      window.dispatchEvent(new KeyboardEvent('keydown', { key: 'n', ctrlKey: true, bubbles: true }));
    });
    await settle();
    const dialog = host.querySelector<HTMLElement>('[role="dialog"]')!;
    expect(dialog).not.toBeNull();

    // Ctrl+W must be ignored while the modal dialog is open.
    await act(async () => {
      window.dispatchEvent(new KeyboardEvent('keydown', { key: 'w', ctrlKey: true, bubbles: true }));
    });
    await settle();
    expect(host.querySelectorAll('.pl-tab:not(.pl-tab-pinned)')).toHaveLength(1);

    await act(async () => {
      dialog.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    });
    await settle();
    expect(host.querySelector('[role="dialog"]')).toBeNull();
  });

  it('cycles tabs with Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+PageDown and Ctrl+PageUp, and closes with Ctrl+W', async () => {
    await mount(library());
    await click('Hand hygiene');
    await click('Client consent');
    const selectedTitle = () => host.querySelector('[role="tablist"][aria-label="Open items"] [role="tab"][aria-selected="true"]')!.textContent;

    expect(selectedTitle()).toContain('Client consent');
    await act(async () => window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', ctrlKey: true, bubbles: true })));
    expect(selectedTitle()).toContain('Home');
    await act(async () => window.dispatchEvent(new KeyboardEvent('keydown', { key: 'PageDown', ctrlKey: true, bubbles: true })));
    expect(selectedTitle()).toContain('Hand hygiene');
    await act(async () => window.dispatchEvent(new KeyboardEvent('keydown', { key: 'PageUp', ctrlKey: true, bubbles: true })));
    expect(selectedTitle()).toContain('Home');
    await act(async () => window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', ctrlKey: true, shiftKey: true, bubbles: true })));
    expect(selectedTitle()).toContain('Client consent');

    await act(async () => window.dispatchEvent(new KeyboardEvent('keydown', { key: 'w', ctrlKey: true, bubbles: true })));
    await settle();
    expect(host.querySelectorAll('.pl-tab:not(.pl-tab-pinned)')).toHaveLength(1);
    expect(selectedTitle()).toContain('Hand hygiene');
  });

  it('supports ArrowLeft, ArrowRight, Home and End roving focus on the tab strip and inspector tabs', async () => {
    await mount(library());
    await click('Hand hygiene');
    await click('Client consent');

    const tabStripTabs = () => Array.from(host.querySelectorAll<HTMLElement>('[role="tablist"][aria-label="Open items"] [role="tab"]'));
    await act(async () => {
      tabStripTabs()[2].focus();
      tabStripTabs()[2].dispatchEvent(new KeyboardEvent('keydown', { key: 'Home', bubbles: true }));
    });
    await new Promise((r) => requestAnimationFrame(() => r(undefined)));
    expect(tabStripTabs()[0].getAttribute('aria-selected')).toBe('true');

    await act(async () => {
      tabStripTabs()[0].dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
    });
    await new Promise((r) => requestAnimationFrame(() => r(undefined)));
    expect(tabStripTabs()[1].getAttribute('aria-selected')).toBe('true');
    expect(document.activeElement).toBe(tabStripTabs()[1]);

    await act(async () => {
      tabStripTabs()[1].dispatchEvent(new KeyboardEvent('keydown', { key: 'End', bubbles: true }));
    });
    await new Promise((r) => requestAnimationFrame(() => r(undefined)));
    expect(tabStripTabs()[2].getAttribute('aria-selected')).toBe('true');

    await act(async () => {
      tabStripTabs()[2].dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true }));
    });
    await new Promise((r) => requestAnimationFrame(() => r(undefined)));
    expect(tabStripTabs()[1].getAttribute('aria-selected')).toBe('true');

    const inspectorTabs = () => Array.from(host.querySelectorAll<HTMLElement>('.pl-doc:not([hidden]) .pl-inspector-tabs [role="tab"]'));
    await act(async () => {
      inspectorTabs()[0].focus();
      inspectorTabs()[0].dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
    });
    await new Promise((r) => requestAnimationFrame(() => r(undefined)));
    expect(inspectorTabs()[1].getAttribute('aria-selected')).toBe('true');
    expect(document.activeElement).toBe(inspectorTabs()[1]);

    await act(async () => {
      inspectorTabs()[1].dispatchEvent(new KeyboardEvent('keydown', { key: 'End', bubbles: true }));
    });
    await new Promise((r) => requestAnimationFrame(() => r(undefined)));
    expect(inspectorTabs()[3].getAttribute('aria-selected')).toBe('true');
  });

  it('traps Tab and Shift+Tab inside dialogs and blocks Escape on blocking recovery prompts', async () => {
    const api = library();
    const item: InterruptedPublication = {
      transaction_id: 'pub-99',
      kind: 'lifecycle',
      profile: 'staff',
      files: ['POL-3.html'],
      stage: 'verified',
      can_resume: true,
      can_roll_back: true,
      problem: null,
    };
    api.interruptedPubs = [item];
    await mount(api);

    const dialog = host.querySelector<HTMLElement>('[role="dialog"]')!;
    const focusables = Array.from(dialog.querySelectorAll<HTMLElement>('button:not(:disabled)'));
    expect(focusables.length).toBeGreaterThanOrEqual(2);

    focusables[focusables.length - 1].focus();
    await act(async () => {
      dialog.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true }));
    });
    expect(document.activeElement).toBe(focusables[0]);

    await act(async () => {
      dialog.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true }));
    });
    expect(document.activeElement).toBe(focusables[focusables.length - 1]);

    await act(async () => {
      dialog.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    });
    expect(host.querySelector('[role="dialog"]')).not.toBeNull();
  });
});
