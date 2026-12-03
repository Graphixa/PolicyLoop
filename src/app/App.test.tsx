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

// jsdom has no layout; ProseMirror asks for rectangles when scrolling the selection into view.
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

// React batches updates made inside one act() scope until it exits, so wait in short steps
// to let timer-driven state changes (debounce, autosave) flush between steps.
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
const buttons = () => Array.from(host.querySelectorAll<HTMLButtonElement>('button'));
const byText = (text: string, scope: ParentNode = host) =>
  Array.from(scope.querySelectorAll<HTMLElement>('button, [role="tab"]')).find((b) => b.textContent?.trim() === text || b.getAttribute('aria-label') === text);
async function click(text: string, scope: ParentNode = host) {
  const el = byText(text, scope) ?? buttons().find((b) => b.textContent?.includes(text));
  if (!el) throw new Error(`No button “${text}”. Page: ${host.textContent?.slice(0, 400)}`);
  await act(async () => el.click());
  await settle();
}
const text = () => host.textContent ?? '';
const docHead = () => host.querySelector('.pl-doc:not([hidden]) .pl-doc-head')?.textContent ?? '';

function library() {
  const api = new FakeBackend();
  api.seed('draft.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body));
  api.seed('waiting.md', sampleSource('POL-2', 'Client consent', 'clinical', '2026-12-10', body), 'awaiting_approval');
  api.seed('live.md', sampleSource('POL-3', 'Privacy', 'clinical', '2026-11-01', body), 'published');
  return api;
}

describe('opening a workspace', () => {
  it('starts on Welcome with recent workspaces and opens one', async () => {
    const api = library();
    api.recent = [{ name: 'Synthetic Clinic', source: 'D:\\Private', output: 'D:\\Staff' }];
    await mount(api, false);
    expect(text()).toContain('Recent workspaces');
    await click('Synthetic Clinic');
    expect(text()).toContain('Needs your attention');
    expect(api.recent[0].source).toBe('D:\\Private');
  });

  it('shows what needs attention once per document and never a version before publishing', async () => {
    await mount(library());
    const attention = host.querySelector('#attention-h')!.parentElement!.textContent!;
    expect(attention).toContain('Client consent');
    expect(attention).toContain('Waiting for your approval');
    expect(attention).toContain('Overdue by 31 days');
    expect(text()).toContain('v1 is live');
    expect(text()).not.toContain('v2');
  });
});

describe('library', () => {
  it('filters by status and search', async () => {
    await mount(library());
    await click('Library');
    expect(host.querySelectorAll('tbody tr')).toHaveLength(3);
    const select = host.querySelector<HTMLSelectElement>('select')!;
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value')!.set!.call(select, 'published');
      select.dispatchEvent(new Event('change', { bubbles: true }));
    });
    expect(host.querySelectorAll('tbody tr')).toHaveLength(1);
    expect(host.querySelector('tbody')!.textContent).toContain('Privacy');
  });
});

describe('document workflow', () => {
  it('moves one document from draft to published, bumping the version only on publish', async () => {
    const api = library();
    await mount(api);
    await click('Hand hygiene');
    expect(docHead()).toContain('Draft');
    expect(docHead()).toContain('Not yet published');

    await click('Send for approval');
    expect(api.calls).toContain('send:Administrator');
    expect(docHead()).toContain('Awaiting approval');
    expect(text()).toContain('Editing is locked');

    await click('Approve');
    expect(docHead()).toContain('Approved');
    expect(docHead()).toContain('Will publish as v1');

    await click('Publish');
    expect(text()).toContain('What staff will see');
    expect(api.calls).not.toContain('publish');
    await click('Publish v1');
    expect(text()).toContain('Hand hygiene v1 is now live for staff.');
    await click('Close');
    expect(docHead()).toContain('Published');
    expect(docHead()).toContain('v1 is live');

    await click('Create new draft');
    expect(text()).toContain('Staff keep seeing v1 until you approve and publish');
    expect(docHead()).toContain('v1 is live');
    expect(docHead()).not.toContain('v2 is live');
  });

  it('keeps the document unchanged and shows the reason when sending for approval fails', async () => {
    const api = new FakeBackend();
    api.seed('bad.md', sampleSource('POL-9', 'Broken link', 'clinical', '2027-01-01', 'See [other](./other.md).\n'));
    await mount(api);
    await click('Broken link');
    await click('Send for approval');
    expect(host.querySelector('.pl-doc:not([hidden])')!.textContent).toContain('Unrenderable');
    expect(docHead()).toContain('Draft');
  });

  it('returns an approved document to draft so it can be edited again', async () => {
    const api = new FakeBackend();
    api.seed('ok.md', sampleSource('POL-4', 'Incident', 'clinical', '2027-01-01', body), 'approved');
    await mount(api);
    await click('Incident');
    expect(docHead()).toContain('Approved');
    await click('Return to draft');
    const dialog = host.querySelector('[role="dialog"]')!;
    await click('Return to draft', dialog);
    expect(api.calls.some((c) => c.startsWith('return:'))).toBe(true);
    expect(docHead()).toContain('Draft');
  });

  it('saves with Ctrl+S, including a visual edit, and leaves untouched bytes alone', async () => {
    const api = library();
    await mount(api);
    await click('Hand hygiene');
    const before = (await api.readDocument('draft.md')).text;
    const doc = host.querySelector<HTMLElement>('.pl-doc:not([hidden])')!;
    await act(async () => {
      doc.dispatchEvent(new KeyboardEvent('keydown', { key: 's', ctrlKey: true, bubbles: true }));
    });
    await settle();
    expect(api.calls).not.toContain('save'); // nothing changed, nothing written
    expect((await api.readDocument('draft.md')).text).toBe(before);

    const editor = (host.querySelector('.tiptap') as HTMLElement & { editor: Editor }).editor;
    await act(async () => {
      editor.chain().focus('end').insertContent(' Everyone.').run();
    });
    await act(async () => {
      doc.dispatchEvent(new KeyboardEvent('keydown', { key: 's', ctrlKey: true, bubbles: true }));
    });
    await settle(50);
    expect(api.calls).toContain('save');
    const after = (await api.readDocument('draft.md')).text;
    expect(after).toContain('All staff. Everyone.');
    expect(after.startsWith(before.split('## Purpose')[0])).toBe(true); // frontmatter and blank line untouched
    expect(docHead()).toContain('Draft');
  });

  it('refuses a visual edit that Markdown cannot represent instead of saving a damaged document', async () => {
    const api = library();
    await mount(api);
    await click('Hand hygiene');
    const before = (await api.readDocument('draft.md')).text;
    const editor = (host.querySelector('.tiptap') as HTMLElement & { editor: Editor }).editor;
    await act(async () => {
      editor.chain().focus('start').insertContent(' Everyone.').run(); // leading space inside a heading
    });
    await act(async () => {
      host.querySelector('.pl-doc:not([hidden])')!.dispatchEvent(new KeyboardEvent('keydown', { key: 's', ctrlKey: true, bubbles: true }));
    });
    await settle(50);
    expect(text()).toContain('cannot be kept in the visual editor');
    expect(api.calls).not.toContain('save');
    expect((await api.readDocument('draft.md')).text).toBe(before);
  });

  it('opens documents the visual editor cannot round-trip in Source view without changing them', async () => {
    const api = new FakeBackend();
    const table = '## Data\n\n| a | b |\n| - | - |\n| 1 | 2 |\n';
    api.seed('table.md', sampleSource('POL-5', 'With table', 'clinical', '2027-01-01', table));
    await mount(api);
    await click('With table');
    expect(text()).toContain('shown in Source view');
    const area = host.querySelector<HTMLTextAreaElement>('textarea.pl-source-area')!;
    expect(area.value).toContain('| 1 | 2 |');
  });
});

describe('autosave', () => {
  const edit = async (api: FakeBackend) => {
    await click('Hand hygiene');
    const editor = (host.querySelector('.tiptap') as HTMLElement & { editor: Editor }).editor;
    await act(async () => {
      editor.chain().focus('end').insertContent(' Everyone.').run();
    });
    return editor;
  };

  it('saves a draft shortly after the last change without any button press', async () => {
    const api = library();
    await mount(api);
    await edit(api);
    expect(api.calls).not.toContain('save');
    expect(text()).toContain('Unsaved changes');
    await settle(1800);
    expect(api.calls).toContain('save');
    expect((await api.readDocument('draft.md')).text).toContain('All staff. Everyone.');
    expect(host.querySelector('.pl-statusbar')!.textContent).toContain('Saved');
  });

  it('pauses autosave after a failure, keeps the text on screen and lets the administrator retry', async () => {
    const api = library();
    await mount(api);
    await edit(api);
    api.failNextSave = true;
    await settle(1800);
    expect(host.querySelector('.pl-statusbar')!.textContent).toContain('Could not save. Disk is full');
    const saves = api.calls.filter((c) => c === 'save').length;
    await settle(1800);
    expect(api.calls.filter((c) => c === 'save')).toHaveLength(saves); // no retry loop
    expect(host.querySelector('.tiptap')!.textContent).toContain('Everyone.');
    await click('Try again');
    expect((await api.readDocument('draft.md')).text).toContain('Everyone.');
  }, 15000);

  it('never autosaves a document that is locked for approval', async () => {
    const api = library();
    await mount(api);
    await click('Client consent');
    expect(host.querySelector<HTMLElement>('.pl-doc:not([hidden]) .tiptap')!.getAttribute('contenteditable')).toBe('false');
    await settle(1800);
    expect(api.calls).not.toContain('save');
  });
});

describe('published and recovery', () => {
  it('lists what staff can see and opens files through the shell', async () => {
    const api = library();
    await mount(api);
    await click('Published');
    expect(host.querySelector('.pl-cards')!.textContent).toContain('Privacy');
    await click('Show in folder');
    expect(api.opened).toEqual([{ path: 'POL-3.html', reveal: true }]);
  });

  it('tells the administrator about interrupted saves on launch without changing anything', async () => {
    const api = library();
    api.interrupted = [{ record: 'r1', path: 'draft.md', status: 'pending', replacement_hash: null }];
    await mount(api);
    expect(text()).toContain('interrupted save');
    expect(text()).toContain('Your documents were not changed');
    expect(host.querySelector('[role="dialog"]')).toBeNull();
  });
});

describe('interrupted publishing', () => {
  const interruptedItem = (over: Partial<InterruptedPublication> = {}): InterruptedPublication => ({
    transaction_id: 'pub-100',
    kind: 'lifecycle',
    profile: 'staff',
    files: ['POL-3.html', 'POL-1.html'],
    stage: 'verified',
    can_resume: true,
    can_roll_back: true,
    problem: null,
    ...over,
  });
  const dialog = () => host.querySelector<HTMLElement>('[role="dialog"]');

  it('asks at open, before anything else, and offers both Resume and Roll back', async () => {
    const api = library();
    api.interruptedPubs = [interruptedItem()];
    await mount(api);
    const d = dialog()!;
    expect(d).not.toBeNull();
    expect(d.getAttribute('aria-modal')).toBe('true');
    expect(d.textContent).toContain('Finish or roll back an interrupted publication');
    expect(d.textContent).toContain('pub-100');
    expect(d.textContent).toContain('2 files');
    expect(byText('Resume', d)).toBeDefined();
    expect(byText('Roll back', d)).toBeDefined();
    expect((byText('Resume', d) as HTMLButtonElement).disabled).toBe(false);
    expect((byText('Roll back', d) as HTMLButtonElement).disabled).toBe(false);
    expect(api.calls).toContain('interrupted_publications');
    expect(api.calls.filter((c) => c.startsWith('resume') || c.startsWith('roll_back'))).toEqual([]);
  });

  it('cannot be dismissed with Escape or by clicking outside, and has no close button', async () => {
    const api = library();
    api.interruptedPubs = [interruptedItem()];
    await mount(api);
    await act(async () => {
      dialog()!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    });
    await act(async () => {
      host.querySelector('.pl-scrim')!.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }));
    });
    await settle();
    expect(dialog()).not.toBeNull();
    expect(byText('Close', dialog()!)).toBeUndefined();
  });

  it('does not appear when nothing is interrupted', async () => {
    const api = library();
    await mount(api);
    expect(api.calls).toContain('interrupted_publications');
    expect(dialog()).toBeNull();
    expect(text()).not.toContain('interrupted publication');
  });

  it('Resume finishes the publication and the prompt goes away', async () => {
    const api = library();
    api.interruptedPubs = [interruptedItem()];
    await mount(api);
    await click('Resume', dialog()!);
    expect(api.calls).toContain('resume:pub-100');
    expect(dialog()).toBeNull();
  });

  it('Roll back asks first, and does nothing if the administrator declines', async () => {
    const api = library();
    api.interruptedPubs = [interruptedItem()];
    await mount(api);
    (window.confirm as ReturnType<typeof vi.fn>).mockReturnValueOnce(false);
    await click('Roll back', dialog()!);
    expect(api.calls.some((c) => c.startsWith('roll_back'))).toBe(false);
    expect(dialog()).not.toBeNull();
    await click('Roll back', dialog()!);
    expect(api.calls).toContain('roll_back:pub-100');
    expect(dialog()).toBeNull();
  });

  it('shows the reason and keeps the prompt when an action fails', async () => {
    const api = library();
    api.interruptedPubs = [interruptedItem({ kind: 'commit_started', can_roll_back: false })];
    api.failNextRecovery = 'Conflicting staff artifact; manual recovery required';
    await mount(api);
    await click('Resume', dialog()!);
    expect(dialog()!.textContent).toContain('Conflicting staff artifact');
    expect(dialog()!.textContent).toContain('Nothing else was changed');
    await click('Resume', dialog()!);
    expect(dialog()).toBeNull();
  });

  it('disables Roll back once publishing has started and says why', async () => {
    const api = library();
    api.interruptedPubs = [interruptedItem({ kind: 'commit_started', can_roll_back: false })];
    await mount(api);
    expect((byText('Roll back', dialog()!) as HTMLButtonElement).disabled).toBe(true);
    expect(dialog()!.textContent).toContain('not available once publishing has started');
  });

  it('never traps the administrator behind a record it cannot act on', async () => {
    const api = library();
    api.interruptedPubs = [interruptedItem({ kind: 'prepared', can_resume: false, can_roll_back: false, files: [], stage: null, problem: 'expected value at line 1' })];
    await mount(api);
    expect(dialog()!.textContent).toContain('could not be read');
    await click('Decide later', dialog()!);
    expect(dialog()).toBeNull();
  });
});

describe('external changes', () => {
  it('adopts another program’s edit silently when there is nothing unsaved', async () => {
    const api = library();
    await mount(api);
    await click('Hand hygiene');
    const original = (await api.readDocument('draft.md')).text;
    api.editExternally('draft.md', original.replace('Keep people safe.', 'Keep everyone safe.'));
    await act(async () => window.dispatchEvent(new Event('focus')));
    await settle();
    expect(text()).toContain('changed outside PolicyLoop');
    expect(host.querySelector('.tiptap')!.textContent).toContain('Keep everyone safe.');
  });

  it('asks which version to keep when there are unsaved changes, and never overwrites silently', async () => {
    const api = library();
    await mount(api);
    await click('Hand hygiene');
    const original = (await api.readDocument('draft.md')).text;
    await click('Source');
    const area = host.querySelector<HTMLTextAreaElement>('textarea.pl-source-area')!;
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value')!.set!.call(area, original.replace('All staff.', 'Mine.'));
      area.dispatchEvent(new Event('input', { bubbles: true }));
    });
    api.editExternally('draft.md', original.replace('Keep people safe.', 'Theirs.'));
    await act(async () => window.dispatchEvent(new Event('focus')));
    await settle();
    expect(text()).toContain('changed outside PolicyLoop while you were editing');
    expect((await api.readDocument('draft.md')).text).toContain('Theirs.');
    await click('Use the version on disk');
    expect(host.querySelector<HTMLTextAreaElement>('textarea.pl-source-area')!.value).toContain('Theirs.');
    expect(text()).not.toContain('while you were editing');
  });
});

describe('new policy', () => {
  it('creates the first collection when there are none and opens the draft in a tab', async () => {
    const api = new FakeBackend();
    api.collections_ = [];
    await mount(api);
    await click('New policy');
    const dialog = host.querySelector<HTMLElement>('[role="dialog"]')!;
    const inputs = dialog.querySelectorAll<HTMLInputElement>('input');
    const setValue = async (el: HTMLInputElement, value: string) =>
      act(async () => {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(el, value);
        el.dispatchEvent(new Event('input', { bubbles: true }));
      });
    await setValue(inputs[0], 'Client consent');
    await setValue(inputs[1], 'Clinical care');
    await click('Create draft', dialog);
    expect(api.collections_.map((c) => c.id)).toEqual(['clinical-care']);
    const created = (await api.summaries('2026-12-02'))[0];
    expect(created.path).toBe('client-consent.md');
    expect(created.id).toBe('CLI-001');
    expect(host.querySelector('[role="dialog"]')).toBeNull();
    expect(host.querySelector('[role="tab"][aria-selected="true"]')!.textContent).toContain('Client consent');
  });
});

describe('tabs', () => {
  it('opens each document once, closes with the button and falls back to the workspace tab', async () => {
    await mount(library());
    await click('Hand hygiene');
    await click('Home');
    await click('Hand hygiene');
    expect(host.querySelectorAll('[role="tab"]').length - 1).toBeGreaterThanOrEqual(1);
    const docTabs = Array.from(host.querySelectorAll('.pl-tab:not(.pl-tab-pinned)'));
    expect(docTabs).toHaveLength(1);
    await click('Close Hand hygiene');
    expect(host.querySelectorAll('.pl-tab:not(.pl-tab-pinned)')).toHaveLength(0);
    expect(host.querySelector('[role="tab"][aria-selected="true"]')!.textContent).toContain('Home');
  });
});

describe('review dates', () => {
  it('sets a review date and tells the administrator that a published document becomes a new draft', async () => {
    const api = library();
    await mount(api);
    await click('Review dates');
    expect(text()).toContain('Overdue');
    await click('Set review date for Privacy');
    const dialog = host.querySelector<HTMLElement>('[role="dialog"]')!;
    const input = dialog.querySelector<HTMLInputElement>('input[type="date"]')!;
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(input, '2027-11-01');
      input.dispatchEvent(new Event('input', { bubbles: true }));
    });
    expect(dialog.textContent).toContain('creates a new draft');
    await click('Set review date', dialog.querySelector('.pl-dialog-foot')!);
    expect((await api.readDocument('live.md')).text).toContain('review_date: "2027-11-01"');
    const row = (await api.summaries('2026-12-02')).find((s) => s.path === 'live.md')!;
    expect(row.state).toBe('draft');
    expect(row.live_version).toBe(1);
  });
});
