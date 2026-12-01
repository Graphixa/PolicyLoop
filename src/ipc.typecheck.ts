import { invoke, type Snapshot } from './ipc';

// Compile-only contract checks. Never called or imported by the application.
export async function checkCommandTypes() {
  const snapshot: Snapshot = await invoke('read_document', {path: 'policy.md'});
  await invoke('save_document', {path: 'policy.md', expected: snapshot.hash, text: snapshot.text});
  await invoke('close_workspace');
  // @ts-expect-error Unknown commands must not cross IPC.
  await invoke('publish_draft');
  // @ts-expect-error Saving requires the previously read hash.
  await invoke('save_document', {path: 'policy.md', text: 'replacement'});
  // @ts-expect-error Revision numbers must be numbers.
  await invoke('restore_checkpoint', {path: 'policy.md', expected: [], number: '1'});
  // @ts-expect-error Read results are snapshots, not strings.
  const text: string = await invoke('read_document', {path: 'policy.md'});
  return text;
}
