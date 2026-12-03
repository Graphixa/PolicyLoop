import { createContext, useContext } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type {
  AttemptInspection,
  AutomationTrigger,
  BackupInspection,
  BackupManifest,
  Change,
  CollectionEntry,
  ConversionReview,
  CustomTemplate,
  DocumentSummary,
  DraftPreview,
  InterruptedPublication,
  PublishedDocument,
  PublishedReviewEntry,
  PublishOptions,
  PublishPlan,
  PublishResult,
  RecentWorkspace,
  RecoveryReport,
  Revision,
  RunOutcome,
  Snapshot,
  ThemeConfig,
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
  createCollection(id: string, name: string, reviewMonths: number, requiredMetadata?: string[]): Promise<void>;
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
  restoreRecovery(record: string, expected: number[]): Promise<Snapshot>;
  /** Unfinished publication transactions; read-only. */
  interruptedPublications(): Promise<InterruptedPublication[]>;
  resumeInterrupted(item: InterruptedPublication): Promise<void>;
  rollBackInterrupted(item: InterruptedPublication): Promise<void>;
  // Branding
  listThemes(): Promise<Record<string, ThemeConfig>>;
  createTheme(id: string, yaml: string): Promise<void>;
  themeDigest(id: string): Promise<number[]>;
  replaceTheme(id: string, expected: number[], yaml: string): Promise<void>;
  draftPreview(path: string, theme: string): Promise<DraftPreview>;
  draftPdf(path: string, theme: string, executable: string): Promise<number[]>;
  // Templates
  listCustomTemplates(): Promise<string[]>;
  customTemplateSnapshot(id: string): Promise<[CustomTemplate, number[]]>;
  createCustomTemplate(id: string, template: CustomTemplate): Promise<void>;
  replaceCustomTemplate(id: string, expected: number[], next: CustomTemplate): Promise<void>;
  customDefault(collection: string): Promise<string | null>;
  setCustomDefault(collection: string, expected: string | null, next: string): Promise<void>;
  clearCustomDefault(collection: string, expected: string): Promise<void>;
  // Backup & restore
  backupWorkspace(destination: string): Promise<BackupManifest>;
  resumeBackupExport(destination: string): Promise<BackupManifest>;
  verifyBackup(path: string): Promise<number>;
  inspectBackup(path: string): Promise<BackupInspection>;
  reconcileBackup(path: string): Promise<void>;
  restoreBackup(backup: string, destination: string, staff: string): Promise<void>;
  inspectRestoreTarget(backup: string, destination: string): Promise<[string, string][]>;
  // DOCX import
  convertDocxReview(bytes: number[], executable: string): Promise<ConversionReview>;
  acceptDocxReview(path: string, expected: number[], metadata: Record<string, string>): Promise<Snapshot>;
  discardDocxReview(): Promise<void>;
  // Automation
  createAutomation(yaml: string): Promise<void>;
  automationPlan(id: string, trigger: AutomationTrigger): Promise<string[]>;
  automationRun(id: string, key: string, trigger: AutomationTrigger, today: string): Promise<RunOutcome>;
  inspectBuiltinAttempts(id: string, key: string, today: string): Promise<AttemptInspection[]>;
  publishedReminders(today: string): Promise<PublishedReviewEntry[]>;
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
  createCollection: (id, name, reviewMonths, requiredMetadata = []) =>
    invoke('create_collection', { id, schema: { schema_version: 1, name, required_metadata: requiredMetadata, review_interval_months: reviewMonths } }),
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
  restoreRecovery: (record, expected) => invoke('restore_recovery', { record, expected }),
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
  listThemes: () => invoke('list_themes'),
  createTheme: (id, yaml) => invoke('create_theme', { id, yaml }),
  themeDigest: (id) => invoke('theme_digest', { id }),
  replaceTheme: (id, expected, yaml) => invoke('replace_theme', { id, expected, yaml }),
  draftPreview: (path, theme) => invoke('draft_preview', { path, theme }),
  draftPdf: (path, theme, executable) => invoke('draft_pdf', { path, theme, executable }),
  listCustomTemplates: () => invoke('list_custom_templates'),
  customTemplateSnapshot: (id) => invoke('custom_template_snapshot', { id }),
  createCustomTemplate: (id, template) => invoke('create_custom_template', { id, template }),
  replaceCustomTemplate: (id, expected, next) => invoke('replace_custom_template', { id, expected, next }),
  customDefault: (collection) => invoke('custom_default', { collection }),
  setCustomDefault: (collection, expected, next) => invoke('set_custom_default', { collection, expected, next }),
  clearCustomDefault: (collection, expected) => invoke('clear_custom_default', { collection, expected }),
  backupWorkspace: (destination) => invoke('backup_workspace', { destination }),
  resumeBackupExport: (destination) => invoke('resume_backup_export', { destination }),
  verifyBackup: (path) => invoke('verify_backup', { path }),
  inspectBackup: (path) => invoke('backup_inspection', { path }),
  reconcileBackup: (path) => invoke('backup_reconcile', { path }),
  restoreBackup: (backup, destination, staff) => invoke('restore_backup', { backup, destination, staff }),
  inspectRestoreTarget: (backup, destination) => invoke('inspect_restore_target', { backup, destination }),
  convertDocxReview: (bytes, executable) => invoke('convert_docx_review', { bytes, executable }),
  acceptDocxReview: (path, expected, metadata) => invoke('accept_docx_review', { path, expected, metadata }),
  discardDocxReview: () => invoke('discard_docx_review'),
  createAutomation: (yaml) => invoke('create_automation', { yaml }),
  automationPlan: (id, trigger) => invoke('automation_plan', { id, trigger }),
  automationRun: (id, key, trigger, today) => invoke('automation_run', { id, key, trigger, today }),
  inspectBuiltinAttempts: (id, key, today) => invoke('inspect_builtin_attempts', { id, key, today }),
  publishedReminders: (today) => invoke('published_reminders', { today }),
};

export const ApiContext = createContext<Api>(tauriApi);
export const useApi = () => useContext(ApiContext);
