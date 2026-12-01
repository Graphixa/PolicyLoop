import { invoke as tauriInvoke } from '@tauri-apps/api/core';

export type Snapshot = { text: string; hash: number[] };
export type Entry = { path: string; title: string; id: string | null; duplicate_id: boolean };
export type Collection = { schema_version: number; name: string; required_metadata: string[]; review_interval_months: number };
export type CollectionEntry = { id: string; schema: Collection };
export type Revision = { schema_version: number; id: string; number: number; hash: number[]; summary: string; source: string };
type ReviewRequest = { schema_version: number; id: string; number: number; hash: number[]; reviewer: string; requested_at_unix: number };
type ReturnDecision = { schema_version: number; id: string; number: number; hash: number[]; reason: string };
export type Change = { line: number; before: string | null; after: string | null };
export type RecoveryReport = { record: string; path: string; status: string };
export type RecoveryPreview = { path: string; original: string; record_hash: number[]; current_hash: number[] | null };

// Mirrors src-tauri/src/main.rs. Rust validates every argument at the boundary.
type Commands = {
  open_workspace: [{source: string; output: string}, string];
  initialise_workspace: [{source: string; output: string; name: string}, string];
  close_workspace: [undefined, void];
  list_documents: [{force?: boolean}, Entry[]];
  read_document: [{path: string}, Snapshot];
  save_document: [{path: string; expected: number[]; text: string}, Snapshot];
  create_document: [{path: string; text: string}, Snapshot];
  list_collections: [undefined, CollectionEntry[]];
  create_collection: [{id: string; schema: Collection}, void];
  inspect_recovery: [undefined, RecoveryReport[]];
  read_recovery: [{record: string}, RecoveryPreview];
  restore_recovery: [{record: string; expected: number[]}, Snapshot];
  restore_previewed_recovery: [{record: string; expectedRecord: number[]; expected: number[]}, Snapshot];
  checkpoint_document: [{path: string; expected: number[]; summary: string}, Revision];
  list_revisions: [{id: string}, Revision[]];
  restore_checkpoint: [{path: string; expected: number[]; number: number}, Snapshot];
  request_review: [{id: string; number: number; reviewer: string}, ReviewRequest];
  review_request: [{id: string; number: number}, ReviewRequest | null];
  return_to_draft: [{id: string; number: number; reason: string}, ReturnDecision];
  returned: [{id: string; number: number}, boolean];
  compare_revision: [{before: string; after: string}, Change[]];
  document_register: [undefined, string];
};

export function invoke<K extends keyof Commands>(
  command: K,
  ...args: Commands[K][0] extends undefined ? [] : [Commands[K][0]]
): Promise<Commands[K][1]> {
  return tauriInvoke(command, args[0]);
}
