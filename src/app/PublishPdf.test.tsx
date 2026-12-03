// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const { openMock } = vi.hoisted(() => ({ openMock: vi.fn() }));
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: (...args: unknown[]) => openMock(...args) }));

import { ApiContext } from './api';
import { DocumentTab } from './DocumentTab';
import { FakeBackend, sampleSource } from './fakeBackend';
import { PublishDialog } from './PublishDialog';
import { PublishingSettings } from './PublishingSettings';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const TYPST = 'C:\\Program Files\\PolicyLoop\\renderer\\typst.exe';
const body = '## Purpose\n\nKeep people safe.\n';
let host: HTMLDivElement;
let root: Root;

beforeEach(() => {
  openMock.mockReset();
  host = document.createElement('div');
  document.body.append(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

const settle = async () => {
  for (let i = 0; i < 4; i += 1) await act(async () => new Promise((r) => setTimeout(r, 5)));
};
const text = () => host.textContent ?? '';
const button = (label: string) => Array.from(host.querySelectorAll<HTMLButtonElement>('button')).find((b) => b.textContent?.trim() === label);
async function click(label: string) {
  const el = button(label);
  if (!el) throw new Error(`No button “${label}”. Page: ${text().slice(0, 500)}`);
  await act(async () => el.click());
  await settle();
}
const fact = (term: string) => {
  const dt = Array.from(host.querySelectorAll('dt')).find((d) => d.textContent === term);
  return dt?.nextElementSibling?.textContent ?? null;
};

async function workspace({ typst, htmlOnlyHistory = false }: { typst: boolean; htmlOnlyHistory?: boolean }) {
  const api = new FakeBackend();
  await api.openWorkspace('D:\\Private', 'D:\\Staff');
  // A document published while Typst was missing leaves an HTML-only profile behind.
  if (htmlOnlyHistory) api.seed('live.md', sampleSource('POL-3', 'Privacy', 'clinical', '2027-11-01', body), 'published');
  api.typstPath = typst ? TYPST : null;
  api.seed('ready.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body), 'approved');
  return api;
}

async function openDialog(api: FakeBackend) {
  const { hash } = await api.readDocument('ready.md');
  const onPublished = vi.fn();
  root = createRoot(host);
  await act(async () =>
    root.render(
      <ApiContext.Provider value={api}>
        <PublishDialog path="ready.md" hash={hash} title="Hand hygiene" onClose={() => undefined} onPublished={onPublished} />
      </ApiContext.Provider>,
    ),
  );
  await settle();
  return onPublished;
}

async function openSettings(api: FakeBackend) {
  root = createRoot(host);
  await act(async () =>
    root.render(
      <ApiContext.Provider value={api}>
        <PublishingSettings />
      </ApiContext.Provider>,
    ),
  );
  await settle();
}

describe('Publish dialog formats', () => {
  it('publishes HTML and PDF when Typst is found in a new workspace', async () => {
    const api = await workspace({ typst: true });
    const onPublished = await openDialog(api);
    expect(fact('Formats')).toBe('Web page (HTML) and PDF');
    expect(fact('Files')).toContain('POL-1.pdf');
    expect(text()).not.toContain('not available on this computer');
    expect(host.querySelector('.pl-banner')).toBeNull();
    await click('Publish v1');
    expect(onPublished).toHaveBeenCalledWith(expect.objectContaining({ files: ['POL-1.html', 'POL-1.pdf'] }));
    expect(api.staffFiles.has('POL-1.pdf')).toBe(true);
  });

  it('explains a missing Typst and lets the administrator choose it, then offers PDF', async () => {
    const api = await workspace({ typst: false });
    await openDialog(api);
    expect(fact('Formats')).toBe('Web page (HTML) only');
    expect(text()).toContain('PDF output needs Typst 0.13.1, which was not found on this computer');
    expect(button('Publish v1')!.disabled).toBe(false);
    openMock.mockResolvedValue('C:\\Tools\\typst.exe');
    await click('Choose Typst location…');
    expect(openMock).toHaveBeenCalledWith(expect.objectContaining({ directory: false, filters: [{ name: 'Typst', extensions: ['exe'] }] }));
    expect(api.calls).toContain('set_typst_path:C:\\Tools\\typst.exe');
    expect(text()).toContain('Typst found at C:\\Tools\\typst.exe.');
    expect(fact('Formats')).toBe('Web page (HTML) and PDF');
  });

  it('distinguishes an HTML-only workspace from a missing renderer and enables PDF in place', async () => {
    const api = await workspace({ typst: true, htmlOnlyHistory: true });
    await openDialog(api);
    expect(fact('Formats')).toBe('Web page (HTML) only');
    expect(text()).toContain('This workspace was first published as web pages only');
    expect(text()).not.toContain('not found on this computer');
    await click('Enable PDF publishing');
    expect(api.calls).toContain('enable_pdf_publishing');
    expect(text()).toContain('PDF publishing is on. A PDF was added to the staff folder for documents already published.');
    expect(api.staffFiles.has('POL-3.pdf')).toBe(true);
    expect(fact('Formats')).toBe('Web page (HTML) and PDF');
    await click('Publish v1');
    expect(api.staffFiles.has('POL-1.pdf')).toBe(true);
  });

  it('blocks publishing when the workspace publishes PDFs but Typst has gone missing', async () => {
    const api = new FakeBackend();
    await api.openWorkspace('D:\\Private', 'D:\\Staff');
    api.typstPath = TYPST;
    api.seed('live.md', sampleSource('POL-3', 'Privacy', 'clinical', '2027-11-01', body), 'published');
    api.typstPath = null;
    api.seed('ready.md', sampleSource('POL-1', 'Hand hygiene', 'clinical', '2027-06-01', body), 'approved');
    await openDialog(api);
    expect(fact('Formats')).toBe('Web page (HTML) and PDF');
    expect(text()).toContain('This workspace publishes PDFs, but Typst 0.13.1 was not found');
    expect(button('Publish v1')!.disabled).toBe(true);
  });
});

describe('Settings > Publishing', () => {
  it('shows where Typst was found and that a new workspace will publish PDFs', async () => {
    const api = await workspace({ typst: true });
    await openSettings(api);
    expect(fact('Location')).toBe(TYPST);
    expect(fact('Version')).toBe('typst 0.13.1 (8ace67d9)');
    expect(fact('Found through')).toBe('PolicyLoop installation in Program Files');
    expect(text()).toContain('the first publish creates a web page and a PDF');
    expect(text()).not.toContain('PDF output is not available on this computer');
  });

  it('shows the reason Typst is missing, accepts a typed location and enables PDF publishing', async () => {
    const api = await workspace({ typst: false, htmlOnlyHistory: true });
    await openSettings(api);
    expect(text()).toContain('Typst 0.13.1 was not found. PolicyLoop looked in its own renderer folder');
    expect(text()).toContain('This workspace publishes web pages only.');
    expect(text()).toContain('adds a PDF for each of the 1 published document');
    expect(button('Enable PDF publishing')!.disabled).toBe(true);
    expect(text()).toContain('Find Typst first.');

    const input = host.querySelector<HTMLInputElement>('input')!;
    const type = async (value: string) =>
      act(async () => {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(input, value);
        input.dispatchEvent(new Event('input', { bubbles: true }));
      });
    await type('C:\\Tools\\evil.exe');
    await click('Use this location');
    expect(text()).toContain('C:\\Tools\\evil.exe is not Typst; choose the file named typst.exe.');
    expect(fact('Location')).toBeNull();

    await type('C:\\Tools\\typst.exe');
    await click('Use this location');
    expect(fact('Location')).toBe('C:\\Tools\\typst.exe');
    expect(fact('Found through')).toBe('Location you chose');
    expect(button('Enable PDF publishing')!.disabled).toBe(false);

    await click('Enable PDF publishing');
    expect(text()).toContain('PDF publishing is on. A PDF was added to the staff folder.');
    expect(text()).toContain('This workspace publishes: Web page (HTML) and PDF.');
    expect(api.staffFiles.has('POL-3.pdf')).toBe(true);

    await click('Clear chosen location');
    expect(api.calls).toContain('set_typst_path:');
    expect(text()).toContain('Chosen Typst location cleared.');
    expect(fact('Location')).toBeNull();
  });

  it('chooses Typst with the native file picker', async () => {
    const api = await workspace({ typst: false });
    await openSettings(api);
    openMock.mockResolvedValue(null);
    await click('Choose Typst location…');
    expect(api.calls.some((c) => c.startsWith('set_typst_path'))).toBe(false);
    openMock.mockResolvedValue('D:\\Apps\\typst.exe');
    await click('Choose Typst location…');
    expect(fact('Location')).toBe('D:\\Apps\\typst.exe');
  });
});

describe('Draft PDF preview', () => {
  it('saves dirty draft edits, compiles via draft_pdf to a temp folder (never staff) and reveals via shell', async () => {
    const api = await workspace({ typst: true });
    api.seed('draft.md', sampleSource('POL-2', 'Hand hygiene draft', 'clinical', '2027-06-01', body));
    const summaries = await api.summaries('2026-12-03');
    const summary = summaries.find((s) => s.path === 'draft.md');

    root = createRoot(host);
    await act(async () =>
      root.render(
        <ApiContext.Provider value={api}>
          <DocumentTab
            path="draft.md"
            summary={summary}
            visible
            today="2026-12-03"
            actor="Administrator"
            collectionName={() => 'Clinical care'}
            onChanged={() => undefined}
            onMeta={() => undefined}
            onPublished={() => undefined}
          />
        </ApiContext.Provider>,
      ),
    );
    await settle();

    await click('Source');
    const area = host.querySelector<HTMLTextAreaElement>('textarea.pl-source-area')!;
    await act(async () => {
      const next = area.value.replace('Keep people safe.', 'Keep all patients safe.');
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value')!.set!.call(area, next);
      area.dispatchEvent(new Event('input', { bubbles: true }));
    });
    await settle();

    await click('Preview as PDF');
    expect((await api.readDocument('draft.md')).text).toContain('Keep all patients safe.');
    expect(api.calls).toContain('draft_pdf:draft.md:default');
    expect(api.calls).toContain('save_draft_pdf:draft.md');
    expect(api.staffFiles.has('POL-2.pdf')).toBe(false);
    expect(api.staffFiles.size).toBe(0);
    expect(api.opened).toHaveLength(1);
    expect(api.opened[0].reveal).toBe(true);
    expect(api.opened[0].path).toContain('policyloop-draft-previews\\draft-draft-preview.pdf');
    expect(api.opened[0].path).not.toContain('D:\\Staff');
    expect(api.draftPdfPreviews.get(api.opened[0].path)).toBeDefined();
    expect(text()).toContain('outside the staff folder');
  });

  it('shows the exact typst_status reason when Typst is unavailable', async () => {
    const api = await workspace({ typst: false });
    api.seed('draft.md', sampleSource('POL-2', 'Hand hygiene draft', 'clinical', '2027-06-01', body));
    const summaries = await api.summaries('2026-12-03');
    const summary = summaries.find((s) => s.path === 'draft.md');

    root = createRoot(host);
    await act(async () =>
      root.render(
        <ApiContext.Provider value={api}>
          <DocumentTab
            path="draft.md"
            summary={summary}
            visible
            today="2026-12-03"
            actor="Administrator"
            collectionName={() => 'Clinical care'}
            onChanged={() => undefined}
            onMeta={() => undefined}
            onPublished={() => undefined}
          />
        </ApiContext.Provider>,
      ),
    );
    await settle();

    await click('Preview as PDF');
    expect(text()).toContain('Typst 0.13.1 was not found. PolicyLoop looked in its own renderer folder');
    expect(api.calls.some((c) => c.startsWith('draft_pdf:'))).toBe(false);
    expect(api.opened).toHaveLength(0);
    expect(api.staffFiles.size).toBe(0);
  });
});
