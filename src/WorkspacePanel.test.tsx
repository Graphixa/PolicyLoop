// @vitest-environment jsdom
import { act } from 'react';
import { createRoot } from 'react-dom/client';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { expect, it, vi } from 'vitest';
import { WorkspacePanel } from './WorkspacePanel';

it('previews recovery and preserves the editor when native restoration rejects a stale hash', async () => {
  vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true);
  vi.spyOn(window, 'confirm').mockReturnValue(true);
  const host = document.createElement('div');
  document.body.append(host);
  const root = createRoot(host);
  const onRead = vi.fn();
  const hash = Array(32).fill(1);
  const recordHash = Array(32).fill(2);
  let conflict = true;
  mockIPC((command, payload) => {
    switch (command) {
      case 'open_workspace': return 'Test workspace';
      case 'list_documents': case 'list_collections': return [];
      case 'inspect_recovery': return [{record:'before-test.yaml',path:'policy.md',status:'ReplacementPresent'}];
      case 'read_recovery': return {path:'policy.md',original:'Saved original',record_hash:recordHash,current_hash:hash};
      case 'restore_previewed_recovery':
        expect(payload).toEqual({record:'before-test.yaml',expectedRecord:recordHash,expected:hash});
        if (conflict) throw new Error('Document changed externally');
        return {text:'Saved original',hash:recordHash};
      default: throw new Error('Unexpected command '+command);
    }
  });
  const click = async (label: string) => {
    const button = [...host.querySelectorAll('button')].find(b=>b.textContent===label);
    expect(button).toBeDefined();
    expect(button!.disabled).toBe(false);
    await act(async()=>button!.click());
  };
  try {
    await act(async()=>root.render(<WorkspacePanel disabled={false} buffer="Unsaved draft" dirty={true} onRead={onRead} onSaved={()=>{}}/>));
    await act(async()=>{
      for (const input of [...host.querySelectorAll('input')].slice(0,2)) {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value')!.set!.call(input,'test-directory');
        input.dispatchEvent(new Event('input',{bubbles:true}));
      }
    });
    await click('Open workspace');
    await click('Inspect recovery records');
    await click('Preview saved original');
    expect(host.querySelector('pre')?.textContent).toBe('Saved original');
    expect(onRead).not.toHaveBeenCalled();
    await click('Restore saved original');
    expect(host.querySelector('[role="alert"]')?.textContent).toContain('Document changed externally');
    expect(onRead).not.toHaveBeenCalled();
    conflict = false;
    await click('Restore saved original');
    expect(onRead).toHaveBeenCalledWith('Saved original');
    expect(host.querySelector('[aria-label="Recovery preview"]')).toBeNull();
  } finally {
    await act(async()=>root.unmount());
    host.remove();
    clearMocks();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  }
});
