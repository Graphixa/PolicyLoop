// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));

import type { Editor } from '@tiptap/core';
import { App } from './App';
import { FakeBackend, sampleSource } from './fakeBackend';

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
  Array.from(scope.querySelectorAll<HTMLElement>('button, [role="tab"], [role="option"], [role="menuitem"]')).find(
    (b) => b.textContent?.trim() === text || b.getAttribute('aria-label') === text,
  );

async function click(text: string, scope: ParentNode = host) {
  const el = byText(text, scope) ?? Array.from(scope.querySelectorAll<HTMLElement>('button, [role="option"], [role="menuitem"]')).find((b) => b.textContent?.includes(text));
  if (!el) throw new Error(`No control “${text}”`);
  await act(async () => el.click());
  await settle();
}

async function setInput(el: HTMLInputElement | HTMLTextAreaElement, value: string) {
  const proto = el.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
  await act(async () => {
    Object.getOwnPropertyDescriptor(proto, 'value')!.set!.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await settle();
}

async function setSelect(el: HTMLSelectElement, value: string) {
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value')!.set!.call(el, value);
    el.dispatchEvent(new Event('change', { bubbles: true }));
  });
  await settle();
}

const text = () => host.textContent ?? '';

describe('recovery actions in Settings > Maintenance', () => {
  it('opens Maintenance from the Home banner and restores an earlier saved version', async () => {
    const api = new FakeBackend();
    const original = sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', '## Purpose\n\nOriginal guidance.\n');
    const replaced = sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', '## Purpose\n\nInterrupted newer save.\n');
    api.seed('hand-hygiene.md', replaced);
    api.seedRecovery('before-1.yaml', 'hand-hygiene.md', original, 'ReplacementPresent');

    await mount(api);
    await click('Open Settings');
    expect(text()).toContain('Interrupted saves recovery');
    expect(text()).toContain('before-1.yaml');

    await click('Restore earlier version');
    expect(api.calls).toContain('restore_recovery:before-1.yaml');
    expect((await api.readDocument('hand-hygiene.md')).text).toBe(original);
  });
});

describe('Settings promoted pages (UX-05)', () => {
  it('manages Branding themes and previews drafts with an explicit future-publications note', async () => {
    const api = new FakeBackend();
    api.seed('hand-hygiene.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body));
    await mount(api);

    await click('Settings');
    await click('Branding');
    expect(text()).toContain('future publications and draft previews only');

    const brandInput = host.querySelector<HTMLInputElement>('label input:not([type="color"]):not([type="number"]):not([type="checkbox"])')!;
    const newThemeInput = host.querySelector<HTMLInputElement>('input[aria-label="New theme ID"]')!;
    await setInput(newThemeInput, 'clinical-brand');
    await click('Create theme');
    expect(api.calls).toContain('create_theme:clinical-brand');

    await setInput(brandInput, 'Riverside Healthcare');
    await click('Save theme “clinical-brand”');
    expect(api.calls).toContain('replace_theme:clinical-brand');

    await click('Preview draft');
    expect(host.querySelector('iframe[title="Draft theme preview"]')).not.toBeNull();
  });

  it('creates collections, creates and updates custom templates, and manages defaults', async () => {
    const api = new FakeBackend();
    await mount(api);

    await click('Settings');
    await click('Templates & collections');
    await setInput(host.querySelector<HTMLInputElement>('input[placeholder="Infection control"]')!, 'Infection control');
    await click('Create collection');
    expect(api.collections_.some((c) => c.id === 'infection-control')).toBe(true);

    await setInput(host.querySelector<HTMLInputElement>('input[placeholder="clinical-procedure"]')!, 'clinic-std');
    await setInput(host.querySelector<HTMLInputElement>('input[placeholder="Clinical procedure"]')!, 'Clinic standard');
    await click('Create template');
    expect(api.calls).toContain('create_template:clinic-std');

    const defaultSelect = host.querySelector<HTMLSelectElement>('select[aria-label="Default template for Clinical care"]')!;
    await setSelect(defaultSelect, 'clinic-std');
    expect(await api.customDefault('clinical')).toBe('clinic-std');

    await setInput(host.querySelector<HTMLTextAreaElement>('textarea')!, '## Purpose\n\nUpdated body.\n');
    await click('Save template changes');
    expect(api.calls).toContain('replace_template:clinic-std');
  });

  it('exports and verifies backups, and restores from the Welcome screen when closed', async () => {
    const api = new FakeBackend();
    api.seed('hand-hygiene.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body));
    await mount(api);

    await click('Settings');
    await click('Backup');
    const folderInput = host.querySelector<HTMLInputElement>('.folder-row input')!;
    await setInput(folderInput, 'D:\\Backups\\2026-12');
    await click('Export backup');
    expect(api.calls).toContain('backup:D:\\Backups\\2026-12');
    await click('Verify backup');
    expect(text()).toContain('Backup verified');

    await click('Switch workspace');
    const summary = host.querySelector<HTMLElement>('.pl-restore-box summary')!;
    await act(async () => summary.click());
    const restoreInputs = host.querySelectorAll<HTMLInputElement>('.pl-restore-box .folder-row input');
    await setInput(restoreInputs[0], 'D:\\Backups\\2026-12');
    await setInput(restoreInputs[1], 'D:\\Restored\\Private');
    await setInput(restoreInputs[2], 'D:\\Restored\\Staff');
    await click('Inspect destination');
    expect(text()).toContain('Destination check:');
    await click('Restore backup');
    expect(api.calls).toContain('restore_backup:D:\\Backups\\2026-12');
  });

  it('imports a DOCX via Pandoc review with structured fields and opens the draft', async () => {
    const api = new FakeBackend();
    await mount(api);

    await click('Settings');
    await click('Import');
    await setInput(host.querySelector<HTMLInputElement>('input[placeholder*="pandoc"]')!, 'C:\\Tools\\pandoc.exe');

    const fileInput = host.querySelector<HTMLInputElement>('input[type="file"]')!;
    const docx = new File([new Uint8Array([0x50, 0x4b, 0x03, 0x04, 0x00])], 'triage-protocol.docx', {
      type: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
    });
    if (!docx.arrayBuffer) {
      Object.defineProperty(docx, 'arrayBuffer', {
        value: async () => new Uint8Array([0x50, 0x4b, 0x03, 0x04, 0x00]).buffer,
      });
    }
    await act(async () => {
      Object.defineProperty(fileInput, 'files', { value: [docx], configurable: true });
      fileInput.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await settle();

    await click('Convert for review');
    expect(api.calls).toContain('convert_docx');
    expect(text()).toContain('Conversion warnings');

    await click('Accept and open draft');
    expect(api.calls.some((c) => c.startsWith('accept_docx:'))).toBe(true);
    expect(host.querySelector('.pl-doc:not([hidden]) .pl-doc-head')?.textContent).toContain('Draft');
  });

  it('creates, plans, runs and inspects local automations and published reminders', async () => {
    const api = new FakeBackend();
    api.seed('live.md', sampleSource('POL-9', 'Overdue policy', 'clinical', '2026-11-01', body), 'published');
    await mount(api);

    await click('Settings');
    await click('Automation');
    await click('Save automation');
    expect(api.calls).toContain('create_automation');

    await click('Dry run');
    expect(text()).toContain('Planned actions: Validate');

    await click('Run automation');
    expect(api.calls).toContain('automation_run:review:daily');
    expect(text()).toContain('Today’s attempts: #1 (succeeded)');

    await click('Check published reminders for today');
    expect(text()).toContain('Overdue policy');
  });
});

describe('editor insert slash menu and restore-point comparison (UX-03)', () => {
  it('supports slash menu and toolbar + Insert at the cursor without enabling lossy nodes', async () => {
    const api = new FakeBackend();
    api.seed('draft.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', '## Purpose\n\nIntro\n'));
    await mount(api);
    await click('Hand hygiene');

    const doc = host.querySelector<HTMLElement>('.pl-doc:not([hidden])')!;
    const editor = (doc.querySelector('.tiptap') as HTMLElement & { editor: Editor }).editor;

    // Type /head at cursor to open the slash menu, confirm Quote/Rule are excluded, and insert Heading 2.
    await act(async () => {
      editor.chain().focus('end').splitBlock().insertContent('/head').run();
    });
    await settle();
    const listbox = host.querySelector<HTMLElement>('[role="listbox"][aria-label="Insert at cursor"]')!;
    expect(listbox).not.toBeNull();
    expect(listbox.textContent).not.toContain('Quote');
    expect(listbox.textContent).not.toContain('Horizontal rule');
    await click('Heading 2', listbox);

    await act(async () => {
      editor.chain().focus('end').insertContent('Training').run();
    });

    // Use + Insert toolbar menu to insert a link at cursor without pre-selecting text.
    await act(async () => {
      editor.chain().focus('end').splitBlock().insertContent('See ').run();
    });
    await click('+ Insert');
    const menu = host.querySelector<HTMLElement>('[role="menu"][aria-label="Insert at cursor"]')!;
    await click('Link', menu);

    const linkBar = doc.querySelector<HTMLFormElement>('.pl-linkbar')!;
    const linkInputs = linkBar.querySelectorAll<HTMLInputElement>('input');
    await setInput(linkInputs[0], 'Policy guide');
    await setInput(linkInputs[1], 'https://example.org/guide');
    await click('Apply', linkBar);

    await act(async () => {
      doc.dispatchEvent(new KeyboardEvent('keydown', { key: 's', ctrlKey: true, bubbles: true }));
    });
    await settle(50);

    const saved = (await api.readDocument('draft.md')).text;
    expect(saved).toContain('## Training');
    expect(saved).toContain('[Policy guide](https://example.org/guide)');
  });

  it('compares the working draft against a saved restore point', async () => {
    const api = new FakeBackend();
    api.seed('draft.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body));
    await mount(api);
    await click('Hand hygiene');

    await click('History');
    await click('Save restore point');
    expect(text()).toContain('Restore point 1');

    const doc = host.querySelector<HTMLElement>('.pl-doc:not([hidden])')!;
    const editor = (doc.querySelector('.tiptap') as HTMLElement & { editor: Editor }).editor;
    await act(async () => {
      editor.chain().focus('end').insertContent(' Extra line.').run();
    });
    await act(async () => {
      doc.dispatchEvent(new KeyboardEvent('keydown', { key: 's', ctrlKey: true, bubbles: true }));
    });
    await settle(50);

    await click('Compare');
    const dialog = host.querySelector<HTMLElement>('[role="dialog"]')!;
    expect(dialog.textContent).toContain('Compare with restore point 1');
    expect(dialog.textContent).toContain('Restore point 1');
    expect(dialog.textContent).toContain('Current text');
    expect(dialog.textContent).toContain('Extra line.');

    await click('Close', dialog);
    await click('Restore');
    expect((await api.readDocument('draft.md')).text).not.toContain('Extra line.');
  });
});


describe('plain-text paste into a policy', () => {
 it('keeps punctuation and paragraph boundaries through save and reopen', async () => {
  const api=new FakeBackend();
  api.seed('paste.md',sampleSource('PASTE-1','Paste policy','clinical','2027-06-01','Initial paragraph.'));
  await mount(api);
  await click('Library');
  await click('Paste policy');
  const content=host.querySelector<HTMLElement>('.tiptap')!;
  const editor=(content as HTMLElement & {editor: Editor}).editor;
  await act(async () => { editor.commands.focus('end'); });
  const paste=new Event('paste',{bubbles:true,cancelable:true});
  Object.defineProperty(paste,'clipboardData',{value:{files:[],getData:(type:string)=>type==='text/plain'?' 100% of staff & families / carers.\n\nSecond paragraph: $20 + 5%.':''}});
  await act(async () => { content.dispatchEvent(paste); });
  await settle(50);
  const doc=host.querySelector<HTMLElement>('.pl-doc:not([hidden])')!;
  await act(async () => {doc.dispatchEvent(new KeyboardEvent('keydown',{key:'s',ctrlKey:true,bubbles:true}));});
  await settle(50);
  const saved=(await api.readDocument('paste.md')).text;
  expect(saved).toContain('Initial paragraph. 100% of staff & families / carers.');
  expect(saved).toContain('\n\nSecond paragraph: $20 + 5%.');
  expect(host.textContent).not.toContain('cannot keep safely');
  await click('Close Paste policy');
  await click('Library');
  await click('Paste policy');
  const reopened=host.querySelector<HTMLElement>('.pl-doc:not([hidden]) .tiptap')!;
  expect(reopened.textContent).toContain('Initial paragraph. 100% of staff & families / carers.');
  expect(reopened.querySelectorAll('p')).toHaveLength(2);
 });
});
