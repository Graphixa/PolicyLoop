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

const settle = async (ms = 25) => {
  for (let waited = 0; waited < ms; waited += 25) {
    await act(async () => {
      await new Promise((r) => setTimeout(r, Math.min(25, ms - waited)));
    });
  }
};

async function mount(api: FakeBackend) {
  await api.openWorkspace('D:\\Private', 'D:\\Staff');
  root = createRoot(host);
  await act(async () => root.render(<App api={api} />));
  await settle();
}

const text = () => host.textContent ?? '';
const dialog = () => host.querySelector<HTMLElement>('[role="dialog"]');

const byText = (label: string, scope: ParentNode = host) =>
  Array.from(scope.querySelectorAll<HTMLElement>('button, [role="tab"]')).find(
    (b) => b.textContent?.trim() === label || b.getAttribute('aria-label') === label,
  );

async function click(label: string, scope: ParentNode = host) {
  const el = byText(label, scope) ?? Array.from(scope.querySelectorAll<HTMLButtonElement>('button')).find((b) => b.textContent?.includes(label));
  if (!el) throw new Error(`No control “${label}”. Page: ${text().slice(0, 400)}`);
  await act(async () => el.click());
  await settle();
}

async function setInput(el: HTMLInputElement | HTMLTextAreaElement, value: string) {
  await act(async () => {
    const proto = el instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(proto, 'value')!.set!.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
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

describe('candidate governance in Approval tab (Priority 1)', () => {
  it('checks candidate status, captures a candidate before approval, and inspects SHA-256 technical details', async () => {
    const api = new FakeBackend();
    api.seed('consent.md', sampleSource('POL-2', 'Client consent', 'clinical', '2027-06-01', body), 'awaiting_approval');
    await mount(api);

    await click('Client consent');
    await click('Approval');

    await click('Check candidate status');
    expect(text()).toContain('Not captured');

    await click('Capture candidate');
    expect(api.calls).toContain('capture_candidate:consent.md:1');
    expect(text()).toContain('Approval candidate captured');
    expect(text()).toContain('Technical details');
    const details = host.querySelector<HTMLDetailsElement>('.pl-details')!;
    expect(details.textContent).toMatch(/Candidate SHA-256: [a-f0-9]{64}/);
  });

  it('withdraws an approved candidate with a reason, reverts approval state, and leaves staff output untouched', async () => {
    const api = new FakeBackend();
    api.seed('incident.md', sampleSource('POL-3', 'Incident reporting', 'clinical', '2027-06-01', body), 'approved');
    api.seed('live.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body), 'published');
    const staffBefore = new Map(api.staffFiles);
    await mount(api);

    await click('Incident reporting');
    await click('Approval');
    await click('Check candidate status');
    expect(text()).toContain('Approved by Administrator');

    await click('Withdraw candidate…');
    const d = dialog()!;
    expect(d.textContent).toContain('Any files already published to staff are not changed');
    const confirmBtn = byText('Confirm withdrawal', d) as HTMLButtonElement;
    expect(confirmBtn.disabled).toBe(true);

    await setInput(d.querySelector('input')!, 'Needs updated scope wording');
    await click('Confirm withdrawal', d);
    expect(api.calls).toContain('withdraw_candidate:POL-3:1');
    expect(text()).toContain('Candidate for restore point 1 withdrawn');
    expect(text()).toContain('Withdrawn by Administrator: Needs updated scope wording');
    expect(host.querySelector('.pl-doc:not([hidden]) .pl-doc-head')?.textContent).toContain('Awaiting approval');
    expect(api.staffFiles).toEqual(staffBefore);
  });

  it('supersedes an earlier candidate with a newer captured candidate while preserving staff output', async () => {
    const api = new FakeBackend();
    api.seed('policy.md', sampleSource('POL-4', 'Infection control', 'clinical', '2027-06-01', body), 'awaiting_approval');
    await mount(api);

    await click('Infection control');
    await click('Approval');
    await click('Capture candidate');
    await click('Return to draft');
    await click('Return to draft', dialog()!);

    // Save a second version and send it for approval, then capture revision 2.
    await click('Source');
    const area = host.querySelector<HTMLTextAreaElement>('.pl-doc:not([hidden]) .pl-source-area')!;
    await setInput(area, `${area.value}\nUpdated wording.\n`);
    await act(async () => {
      host.querySelector<HTMLElement>('.pl-doc:not([hidden])')!.dispatchEvent(new KeyboardEvent('keydown', { key: 's', ctrlKey: true, bubbles: true }));
    });
    await settle();
    await click('Send for approval');
    await click('Approval');

    const revSelect = host.querySelector<HTMLSelectElement>('.pl-inspector-panel select')!;
    await setSelect(revSelect, '2');
    await click('Capture candidate');

    await setSelect(revSelect, '1');
    await click('Supersede candidate…');
    const d = dialog()!;
    await click('Confirm supersession', d);
    expect(api.calls).toContain('supersede_candidate:POL-4:1:2');
    expect(text()).toContain('Restore point 1 superseded by restore point 2');
  });
});

describe('document move, rename and move recovery (Priority 2)', () => {
  it('previews and executes an unlinked move from Library, updating open tab path and preserving history', async () => {
    const api = new FakeBackend();
    api.seed('hand-hygiene.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body), 'approved');
    await mount(api);

    await click('Hand hygiene');
    await click('Library');
    await click('Move or rename Hand hygiene');

    const d = dialog()!;
    await setInput(d.querySelector('input')!, 'clinical/hand-hygiene.md');
    await click('Preview move', d);
    expect(d.textContent).toContain('Ready to move hand-hygiene.md to clinical/hand-hygiene.md');

    await click('Confirm move', d);
    expect(api.calls).toContain('move_unlinked:hand-hygiene.md->clinical/hand-hygiene.md');
    expect(d.textContent).toContain('Moved hand-hygiene.md to clinical/hand-hygiene.md');
    await click('Done', d);

    expect((await api.revisions('POL-1')).length).toBe(1);
    const tabs = Array.from(host.querySelectorAll('.pl-tab'));
    expect(tabs.some((t) => t.textContent?.includes('Hand hygiene'))).toBe(true);
    await click('Home');
    expect((await api.summaries('2026-12-02')).some((s) => s.path === 'clinical/hand-hygiene.md')).toBe(true);
  });

  it('previews and executes a linked move from the document header, rewriting relative Markdown links across documents', async () => {
    const api = new FakeBackend();
    api.seed('policies/hand-hygiene.md', sampleSource('CLI-001', 'Hand hygiene', 'clinical', '2027-06-01', body));
    api.seed('sub/guide.md', sampleSource('CLI-002', 'Clinical guide', 'clinical', '2027-06-01', '## References\n\nSee [Hand hygiene](../policies/hand-hygiene.md).\n'));
    await mount(api);

    await click('Hand hygiene');
    await click('Move / Rename');
    const d = dialog()!;
    await setInput(d.querySelector('input')!, 'archive/hand-hygiene.md');
    await click('Preview move', d);

    expect(d.textContent).toContain('Linked move required');
    expect(d.textContent).toContain('sub/guide.md');

    await click('Confirm linked move', d);
    expect(d.textContent).toContain('Links updated');
    expect(d.textContent).toContain('1');
    await click('Done', d);

    const updatedGuide = await api.readDocument('sub/guide.md');
    expect(updatedGuide.text).toContain('../archive/hand-hygiene.md');
  });

  it('blocks moving over an existing destination file or invalid path without changing either document', async () => {
    const api = new FakeBackend();
    api.seed('a.md', sampleSource('POL-1', 'Alpha policy', 'clinical', '2027-06-01', body));
    api.seed('b.md', sampleSource('POL-2', 'Beta policy', 'clinical', '2027-06-01', body));
    await mount(api);

    await click('Library');
    await click('Move or rename Alpha policy');
    const d = dialog()!;
    await setInput(d.querySelector('input')!, 'b.md');
    await click('Preview move', d);

    expect(d.textContent).toContain('Destination already exists');
    expect(byText('Confirm move', d)).toBeUndefined();
    await click('Cancel', d);
    expect((await api.readDocument('a.md')).text).toContain('Alpha policy');
  });

  it('recovers interrupted moves and linked migrations in Settings > Maintenance', async () => {
    const api = new FakeBackend();
    const srcText = sampleSource('POL-1', 'First policy', 'clinical', '2027-06-01', body);
    const sameText = sampleSource('POL-2', 'Renamed policy', 'clinical', '2027-06-01', body);
    const linkedSrc = sampleSource('POL-3', 'Target policy', 'clinical', '2027-06-01', body);
    const refText = sampleSource('POL-4', 'Referencing guide', 'clinical', '2027-06-01', '## Links\n\nSee [Target](target.md).\n');

    api.seed('old.md', srcText);
    const oldSnap = await api.readDocument('old.md');
    api.seedMoveRecord('mv-retry', 'old.md', 'moved.md', oldSnap.hash, 'SourceOnly');

    api.seed('dir/one.md', sameText);
    api.seed('dir/two.md', sameText);
    const sameSnap = await api.readDocument('dir/one.md');
    api.seedMoveRecord('mv-rename', 'dir/one.md', 'dir/two.md', sameSnap.hash, 'BothMatching');

    api.seed('target.md', linkedSrc);
    api.seed('guide.md', refText);
    const targetSnap = await api.readDocument('target.md');
    const [, digest] = await api.linkedMovePreview('target.md', 'sub/target.md', targetSnap.hash);
    await api.reserveLinkedMove('mig-1', 'target.md', 'sub/target.md', targetSnap.hash, digest);
    await api.executeLinkedMove('mig-1');

    await mount(api);
    await click('Settings');
    await click('Maintenance');

    expect(text()).toContain('Document moves and migrations');
    await click('Retry move');
    expect(api.calls).toContain('retry_move:mv-retry');
    expect(text()).toContain('Retried move old.md → moved.md');

    await click('Complete interrupted rename');
    expect(api.calls).toContain('resume_rename:dir/one.md->dir/two.md');
    expect(text()).toContain('Completed interrupted rename to dir/two.md');

    await click('Inspect');
    expect(text()).toContain('destination-created');

    await click('Restore originals');
    expect(api.calls).toContain('rollback_linked_move:mig-1');
    expect((await api.readDocument('guide.md')).text).toContain('target.md');

    await click('Acknowledge reconciled');
    expect(api.calls).toContain('acknowledge_migration:mig-1');
    expect(text()).toContain('reconciled');
  });
});

describe('raster asset import and insertion (Priority 3)', () => {
  it('imports a valid PNG image and inserts a Markdown image reference without losing prior visual edits', async () => {
    const api = new FakeBackend();
    api.seed('policies/hand-hygiene.md', sampleSource('CLI-001', 'Hand hygiene', 'clinical', '2027-06-01', body));
    await mount(api);

    await click('Hand hygiene');
    const doc = host.querySelector<HTMLElement>('.pl-doc:not([hidden])')!;
    const editor = (doc.querySelector('.tiptap') as HTMLElement & { editor: Editor }).editor;
    await act(async () => {
      editor.chain().focus('end').insertContent(' Visual note saved.').run();
    });

    await click('+ Insert', doc);
    await click('Image', doc);
    const d = dialog()!;

    const pngBytes = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x00]);
    const pngFile = new File([pngBytes], 'hand-wash-diagram.png', { type: 'image/png' });
    Object.defineProperty(pngFile, 'arrayBuffer', { value: async () => pngBytes.buffer });

    const fileInput = d.querySelector<HTMLInputElement>('input[type="file"]')!;
    await act(async () => {
      Object.defineProperty(fileInput, 'files', { value: [pngFile], configurable: true });
      fileInput.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await settle();

    expect(api.calls).toContain('import_asset:policies/hand-hygiene.md');
    expect(d.textContent).toContain('../../assets/');

    await setInput(d.querySelector<HTMLInputElement>('input[placeholder*="Describe"]')!, 'Five-step hand wash chart');
    await setInput(d.querySelector<HTMLInputElement>('input[type="number"]')!, '80');
    await click('Insert into document', d);

    const area = host.querySelector<HTMLTextAreaElement>('.pl-doc:not([hidden]) .pl-source-area')!;
    expect(area.value).toContain('Visual note saved.');
    expect(area.value).toMatch(/!\[Five-step hand wash chart\]\(\.\.\/\.\.\/assets\/[a-f0-9]{64}\.png\)\{width=80%\}/);
    expect(text()).toContain('Image inserted in Source view');
  });

  it('rejects unsupported or non-raster files safely during image import', async () => {
    const api = new FakeBackend();
    api.seed('draft.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body));
    await mount(api);

    await click('Hand hygiene');
    await click('Source');
    await click('Import image…');
    const d = dialog()!;

    const badBytes = new TextEncoder().encode('<svg></svg>');
    const svgFile = new File([badBytes], 'diagram.svg', { type: 'image/svg+xml' });
    Object.defineProperty(svgFile, 'arrayBuffer', { value: async () => badBytes.buffer });

    const fileInput = d.querySelector<HTMLInputElement>('input[type="file"]')!;
    await act(async () => {
      Object.defineProperty(fileInput, 'files', { value: [svgFile], configurable: true });
      fileInput.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await settle();

    expect(d.textContent).toContain('Unsupported raster asset format');
    expect(byText('Insert into document', d)).toBeUndefined();
  });
});

describe('CSV register export, published review reminders and missing file restore (Priority 4)', () => {
  it('exports a CSV register with formula-prefix neutralisation from Review dates', async () => {
    const api = new FakeBackend();
    api.seed('a.md', sampleSource('POL-1', '=HYPERLINK("bad")', 'clinical', '2026-12-10', body));
    api.seed('b.md', sampleSource('POL-2', 'Privacy policy', 'clinical', '2027-05-01', body));
    await mount(api);

    await click('Review dates');
    await click('Export register (CSV)');
    const d = dialog()!;
    expect(api.calls).toContain('document_register');
    const preview = d.querySelector('textarea')!.value;
    expect(preview).toContain('ID,Title,Path,Duplicate ID');
    expect(preview).toContain("'=HYPERLINK");
    await click('Download CSV', d);
    expect(d.textContent).toContain('policyloop-register.csv');
  });

  it('displays published review reminders, published revision review schedule, and restores a missing staff file from Published', async () => {
    const api = new FakeBackend();
    api.seed('overdue.md', sampleSource('POL-1', 'Sharps disposal', 'clinical', '2026-10-01', body), 'published');
    api.staffFiles.delete('POL-1.html');
    await mount(api);

    await click('Published');
    expect(text()).toContain('1 published policy is overdue or due for review today');
    expect(text()).toContain('This file is missing from the staff folder.');

    await click('Published review schedule');
    expect(text()).toContain('Published review schedule');
    expect(text()).toContain('rev 1');
    expect(text()).toContain('overdue');

    await click('Restore missing file');
    const d = dialog()!;
    await click('Restore file', d);
    expect(api.calls).toContain('publication_restore_missing:tx-seed-1:POL-1.html');
    expect(text()).toContain('Restored missing staff file “POL-1.html”');
    expect(text()).toContain('Show in folder');
  });
});

describe('batch and theme-only rebuild publishing (Priority 5)', () => {
  it('rebuilds all approved and currently published documents in batch while explicitly excluding drafts and reporting persistent results', async () => {
    const api = new FakeBackend();
    api.seed('live.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body), 'published');
    // Edit the working draft of POL-1 so it has unapproved working text while v1 remains live.
    const liveSnap = await api.readDocument('live.md');
    await api.saveDocument('live.md', liveSnap.hash, `${liveSnap.text}\nUnapproved draft note.\n`);
    api.seed('approved.md', sampleSource('POL-2', 'Incident reporting', 'clinical', '2027-06-01', body), 'approved');
    api.seed('draft.md', sampleSource('POL-3', 'Draft policy', 'clinical', '2027-06-01', body));
    await mount(api);

    await click('Published');
    await click('Rebuild all');
    const d = dialog()!;

    expect(d.textContent).toContain('Hand hygiene (POL-1) — Live revision 1 (newer draft changes excluded)');
    expect(d.textContent).toContain('Incident reporting (POL-2) — Approved revision 1');
    expect(d.textContent).toContain('Draft policy');
    expect(d.textContent).toContain('Draft only — not yet approved');

    await click('Publish 2 selected', d);
    expect(d.textContent).toContain('Published library rebuilt');
    expect(d.textContent).toContain('POL-1.html');
    expect(d.textContent).toContain('POL-2.html');

    const staffHtml = new TextDecoder().decode(new Uint8Array(api.staffFiles.get('POL-1.html')!));
    expect(staffHtml).not.toContain('Unapproved draft note.');
    expect(api.staffFiles.has('POL-3.html')).toBe(false);
    await click('Done', d);
    expect(text()).toContain('Incident reporting');
  });

  it('applies branding to currently published documents after checking current dependency impact, and blocks when dependency review is required', async () => {
    const api = new FakeBackend();
    await api.createTheme('clinical-brand', "schema_version: 1\ntokens:\n  brand: 'Riverside Clinic'\n  accent: '#1a4543'\n");
    api.seed('components/shared.md', '## Shared clause\n\nFollow hygiene guidelines.\n');
    api.seed('live.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', `${body}\n{{include:components/shared.md}}\n`), 'published');
    await mount(api);

    await click('Published');
    await click('Apply branding to published documents');
    let d = dialog()!;
    expect(d.textContent).toContain('Unchanged dependencies — ready');
    await setSelect(d.querySelector('select')!, 'clinical-brand');
    await click('Apply branding', d);
    expect(d.textContent).toContain('Branding applied to published documents');
    expect(d.textContent).toContain('clinical-brand');
    const updatedHtml = new TextDecoder().decode(new Uint8Array(api.staffFiles.get('POL-1.html')!));
    expect(updatedHtml).toContain('Riverside Clinic');
    await click('Done', d);

    // Mutate the pinned component dependency: theme-only rebuild must now block cleanly.
    const compSnap = await api.readDocument('components/shared.md');
    await api.saveDocument('components/shared.md', compSnap.hash, '## Shared clause\n\nChanged clause.\n');
    await click('Apply branding to published documents');
    d = dialog()!;
    expect(d.textContent).toContain('requires new approval');
    const applyBtn = byText('Apply branding', d) as HTMLButtonElement;
    expect(applyBtn.disabled).toBe(true);
  });
});

describe('reference lookup, metadata diagnostics, scalar editing and Markdown copy (Priorities 6 & 7)', () => {
  it('finds documents by stable ID, highlights duplicate IDs, and reports ambiguous reference lookups', async () => {
    const api = new FakeBackend();
    api.seed('a.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body));
    api.seed('b.md', sampleSource('POL-DUP', 'Copy one', 'clinical', '2027-06-01', body));
    api.seed('c.md', sampleSource('POL-DUP', 'Copy two', 'clinical', '2027-06-01', body));
    await mount(api);

    await click('Library');
    expect(text()).toContain('Duplicate ID');

    const refInput = host.querySelector<HTMLInputElement>('input[placeholder*="Open by ID"]')!;
    await setInput(refInput, 'POL-1');
    await click('Find by ID');
    expect(host.querySelector('.pl-doc:not([hidden]) .pl-title-input')).not.toBeNull();
    expect((host.querySelector('.pl-doc:not([hidden]) .pl-title-input') as HTMLInputElement).value).toBe('Hand hygiene');

    await click('Library');
    await setInput(host.querySelector<HTMLInputElement>('input[placeholder*="Open by ID"]')!, 'POL-DUP');
    await click('Find by ID');
    expect(text()).toContain('Ambiguous document reference: POL-DUP');
  });

  it('runs metadata diagnostics, edits and adds scalar properties while protecting system keys, preserves unsupported YAML, and downloads a .md copy', async () => {
    const api = new FakeBackend();
    await api.createCollection('clinical_req', 'Clinical required', 12, ['owner', 'review_date']);
    const withExtra = `---\nid: POL-1\ntitle: "Hand hygiene"\ncollection: clinical_req\nowner: "Infection team"\ncustom_tag: initial\n---\n\n${body}`;
    api.seed('draft.md', withExtra);
    api.seed('weird.md', '---\nid: POL-9\ntitle: "Complex YAML doc"\ncollection: clinical\n123: non_string_key\n---\n\n## Purpose\n\nBody.\n');
    await mount(api);

    await click('Hand hygiene');
    await click('Check properties');
    expect(api.calls).toContain('metadata_diagnostics:draft.md');
    expect(text()).toContain('Missing required field for Clinical required: review_date');

    // Attempt protected key -> rejected without modifying source.
    await setInput(host.querySelector<HTMLInputElement>('input[placeholder*="clinical_lead"]')!, 'approval');
    await setInput(host.querySelector<HTMLInputElement>('input[placeholder="Value"]')!, 'forged');
    await click('Add property');
    expect(text()).toContain('protected and cannot be edited');

    // Add scalar property + edit existing custom_tag.
    await setInput(host.querySelector<HTMLInputElement>('input[placeholder*="clinical_lead"]')!, 'clinical_lead');
    await setInput(host.querySelector<HTMLInputElement>('input[placeholder="Value"]')!, 'Dr Patel');
    await click('Add property');

    const customInput = host.querySelector<HTMLInputElement>('input[id="prop-custom_tag-draft.md"]')!;
    await act(async () => {
      customInput.focus();
      customInput.value = 'revised';
      customInput.blur();
    });
    await settle();

    // Save with Ctrl+S and verify both properties are written cleanly.
    await act(async () => {
      host.querySelector<HTMLElement>('.pl-doc:not([hidden])')!.dispatchEvent(new KeyboardEvent('keydown', { key: 's', ctrlKey: true, bubbles: true }));
    });
    await settle();
    const saved = (await api.readDocument('draft.md')).text;
    expect(saved).toContain('"clinical_lead": "Dr Patel"');
    expect(saved).toContain('"revised"');

    // Export .md copy safely.
    const origCreate = URL.createObjectURL;
    const origClick = HTMLAnchorElement.prototype.click;
    const createSpy = vi.fn(() => 'blob:mock');
    const revokeSpy = vi.fn();
    URL.createObjectURL = createSpy;
    URL.revokeObjectURL = revokeSpy;
    HTMLAnchorElement.prototype.click = vi.fn();
    try {
      await click('Download .md copy');
      expect(createSpy).toHaveBeenCalledTimes(1);
    } finally {
      URL.createObjectURL = origCreate;
      HTMLAnchorElement.prototype.click = origClick;
    }

    // Unsupported YAML (non-string key) must fall back to Source without silent loss.
    await click('Library');
    await click('Complex YAML doc');
    expect(text()).toContain('Structured property editing is unavailable');
    expect((await api.readDocument('weird.md')).text).toContain('123: non_string_key');
  });

  it('maintains accessible labels and focusable controls across migrated dialogs and inspector tabs', async () => {
    const api = new FakeBackend();
    api.seed('draft.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body), 'approved');
    await mount(api);

    await click('Library');
    assertAccessibleControls(host);
    await click('Move or rename Hand hygiene');
    assertAccessibleControls(dialog()!);
    await click('Cancel', dialog()!);

    await click('Published');
    assertAccessibleControls(host);
    await click('Rebuild all');
    assertAccessibleControls(dialog()!);
    await click('Cancel', dialog()!);

    await click('Review dates');
    assertAccessibleControls(host);
    await click('Export register (CSV)');
    assertAccessibleControls(dialog()!);
    await click('Close', dialog()!);

    await click('Hand hygiene');
    assertAccessibleControls(host);
    await click('Approval');
    assertAccessibleControls(host);
  });
});
