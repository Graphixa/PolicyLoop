// @vitest-environment jsdom
import React from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { flushSync } from 'react-dom';
import { afterEach, describe, expect, it, vi } from 'vitest';

const openMock = vi.fn();
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: (...args: unknown[]) => openMock(...args) }));

const { FolderField } = await import('./FolderField');

describe('FolderField', () => {
  const roots: { root: Root; host: HTMLElement }[] = [];
  afterEach(() => {
    for (const entry of roots.splice(0)) {
      entry.root.unmount();
      entry.host.remove();
    }
    openMock.mockReset();
  });

  function mount(node: React.ReactNode) {
    const host = document.createElement('div');
    document.body.appendChild(host);
    const root = createRoot(host);
    roots.push({ root, host });
    flushSync(() => root.render(node));
    return host;
  }

  it('shows the resolved path beneath the typed-path fallback', () => {
    const host = mount(<FolderField label="Private source folder" value={'D:\\Clinic\\source'} onChange={() => {}} disabled={false} />);
    expect(host.querySelector('input')?.value).toBe('D:\\Clinic\\source');
    expect(host.textContent).toContain('Resolved path: D:\\Clinic\\source');
    expect(host.querySelector('label')?.getAttribute('for')).toBe(host.querySelector('input')?.id);
  });

  it('describes the input with its hint when one is supplied', () => {
    const host = mount(<FolderField label="Staff output folder" hint="Staff read this folder." value="" onChange={() => {}} disabled={false} />);
    const input = host.querySelector('input') as HTMLInputElement;
    const hint = host.querySelector('.folder-hint') as HTMLElement;
    expect(hint.textContent).toBe('Staff read this folder.');
    expect(input.getAttribute('aria-describedby')).toBe(hint.id);
  });

  it('adds no description reference without a hint', () => {
    const host = mount(<FolderField label="Staff output folder" value="" onChange={() => {}} disabled={false} />);
    expect(host.querySelector('input')?.hasAttribute('aria-describedby')).toBe(false);
    expect(host.querySelector('.folder-hint')).toBeNull();
  });

  it('passes the chosen directory back through onChange and ignores cancelled dialogs', async () => {
    const onChange = vi.fn();
    const host = mount(<FolderField label="Staff output folder" value="" onChange={onChange} disabled={false} />);
    const button = Array.from(host.querySelectorAll('button')).find((b) => b.textContent === 'Choose folder…') as HTMLButtonElement;

    openMock.mockResolvedValueOnce('D:\\Clinic\\staff');
    button.click();
    await vi.waitFor(() => expect(onChange).toHaveBeenCalledWith('D:\\Clinic\\staff'));
    expect(openMock).toHaveBeenCalledWith(expect.objectContaining({ directory: true, multiple: false }));

    onChange.mockClear();
    openMock.mockResolvedValueOnce(null);
    button.click();
    await vi.waitFor(() => expect(openMock).toHaveBeenCalledTimes(2));
    expect(onChange).not.toHaveBeenCalled();
  });
});
