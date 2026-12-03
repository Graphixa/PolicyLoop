import { createContext, useContext } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type {
  Change,
  CollectionEntry,
  DocumentSummary,
  InterruptedPublication,
  PublishedDocument,
  PublishOptions,
  PublishPlan,
  PublishResult,
  RecentWorkspace,
  RecoveryReport,
  Revision,
  Snapshot,
  WorkspaceStatus,
} from './types';

/** Everything the application shell needs from the Rust core. Tests supply an in-memory implementation. */
export interface Api {
  status(): Promise<WorkspaceStatus | null>;
  recentWorkspaces(): Promise<RecentWorkspace[]>;
  rememberWorkspace(workspace: RecentWorkspace): Promise<void>;
  forgetWorkspace(source: string): Promise<void>;
  openWorkspace(source: string, output: string): Promise<string>;
  initialiseWorkspace(source: string, output: string, name: string): Promise<string>;
  closeWorkspace(): Promise<void>;
  summaries(today: string): Promise<DocumentSummary[]>;
  published(today: string): Promise<PublishedDocument[]>;
  collections(): Promise<CollectionEntry[]>;
  readDocument(path: string): Promise<Snapshot>;
  saveDocument(path: string, expected: number[], text: string): Promise<Snapshot>;
  createCollection(id: string, name: string, reviewMonths: number): Promise<void>;
  createPolicy(input: { path: string; id: string; title: string; collection: string; fields: Record<string, string> }): Promise<Snapshot>;
  sendForApproval(path: string, expected: number[], reviewer: string): Promise<number>;
  approve(path: string, expected: number[], actor: string): Promise<number>;
  returnToDraft(path: string, expected: number[], reason: string): Promise<void>;
  publishPlan(path: string, expected: number[], options: PublishOptions): Promise<PublishPlan>;
  publish(path: string, expected: number[], options: PublishOptions): Promise<PublishResult>;
  revisions(id: string): Promise<Revision[]>;
  checkpoint(path: string, expected: number[], summary: string): Promise<Revision>;
  restoreCheckpoint(path: string, expected: number[], number: number): Promise<Snapshot>;
  compare(before: string, after: string): Promise<Change[]>;
  openInShell(path: string, reveal: boolean): Promise<void>;
  bundledTypst(): Promise<string | null>;
  recovery(): Promise<RecoveryReport[]>;
  /** Unfinished publication transactions; read-only. */
  interruptedPublications(): Promise<InterruptedPublication[]>;
  resumeInterrupted(item: InterruptedPublication): Promise<void>;
  rollBackInterrupted(item: InterruptedPublication): Promise<void>;
}

/** Recovery reuses the existing commands; the transaction kind decides which one applies. */
async function renderer(): Promise<string | null> {
  try {
    return await invoke<string>('bundled_typst');
  } catch {
    return null;
  }
}

export const tauriApi: Api = {
  status: () => invoke('workspace_status'),
  recentWorkspaces: () => invoke('recent_workspaces'),
  rememberWorkspace: (w) => invoke('remember_workspace', { name: w.name, source: w.source, output: w.output }),
  forgetWorkspace: (source) => invoke('forget_workspace', { source }),
  openWorkspace: (source, output) => invoke('open_workspace', { source, output }),
  initialiseWorkspace: (source, output, name) => invoke('initialise_workspace', { source, output, name }),
  closeWorkspace: () => invoke('close_workspace'),
  summaries: (today) => invoke('document_summaries', { today }),
  published: (today) => invoke('published_documents', { today }),
  collections: () => invoke('list_collections'),
  readDocument: (path) => invoke('read_document', { path }),
  saveDocument: (path, expected, text) => invoke('save_document', { path, expected, text }),
  createCollection: (id, name, reviewMonths) =>
    invoke('create_collection', { id, schema: { schema_version: 1, name, required_metadata: [], review_interval_months: reviewMonths } }),
  createPolicy: ({ path, id, title, collection, fields }) => invoke('create_policy', { path, id, title, collection, fields }),
  sendForApproval: (path, expected, reviewer) => invoke('send_for_approval', { path, expected, reviewer }),
  approve: (path, expected, actor) => invoke('approve_document', { path, expected, actor }),
  returnToDraft: (path, expected, reason) => invoke('return_document_to_draft', { path, expected, reason }),
  publishPlan: (path, expected, options) => invoke('publish_plan', { path, expected, options }),
  publish: (path, expected, options) => invoke('publish_document', { path, expected, options }),
  revisions: (id) => invoke('list_revisions', { id }),
  checkpoint: (path, expected, summary) => invoke('checkpoint_document', { path, expected, summary }),
  restoreCheckpoint: (path, expected, number) => invoke('restore_checkpoint', { path, expected, number }),
  compare: (before, after) => invoke('compare_revision', { before, after }),
  openInShell: (path, reveal) => invoke('open_in_shell', { path, reveal }),
  recovery: () => invoke('inspect_recovery'),
  interruptedPublications: () => invoke('interrupted_publications'),
  resumeInterrupted: async ({ transaction_id: id, kind }) => {
    const r = await renderer();
    if (kind === 'commit_started') return invoke('publication_resume', { id, renderer: r });
    if (kind === 'lifecycle') return invoke('lifecycle_apply', { id, rollback: false, allowRemoval: false, renderer: r });
    if (kind === 'replacement') return invoke('publication_replacement_execute', { id, renderer: r });
    throw new Error('This publication has nothing to resume.');
  },
  rollBackInterrupted: async ({ transaction_id: id, kind }) => {
    const r = await renderer();
    if (kind === 'prepared') return invoke('publication_abort', { id });
    if (kind === 'lifecycle') return invoke('lifecycle_apply', { id, rollback: true, allowRemoval: false, renderer: r });
    if (kind === 'replacement') return invoke('publication_replacement_rollback', { id, renderer: r });
    throw new Error('This publication cannot be rolled back once publishing has started.');
  },
  bundledTypst: async () => {
    try {
      return await invoke<string>('bundled_typst');
    } catch {
      return null;
    }
  },
};

export const ApiContext = createContext<Api>(tauriApi);
export const useApi = () => useContext(ApiContext);
