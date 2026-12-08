import { createContext, useContext } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type {
  ApprovalCandidate,
  AttemptInspection,
  AutomationTrigger,
  BackupInspection,
  BackupManifest,
  CandidateSupersession,
  CandidateWithdrawal,
  Change,
  CollectionEntry,
  ConversionReview,
  CustomTemplate,
  DocumentReference,
  DocumentSummary,
  DraftPreview,
  FinalApproval,
  InterruptedPublication,
  LinkedMoveArtifactState,
  LinkedMovePlan,
  ManifestChange,
  MetadataDiagnostic,
  MovePreflight,
  MoveRecord,
  MoveRecordStatus,
  OutputProfile,
  PublicationImpactReport,
  PublicationJournal,
  PublicationSelection,
  PublishedDocument,
  PublishedReviewEntry,
  PublishOptions,
  PublishPlan,
  PublishResult,
  EnablePdfResult,
  PdfPublishingStatus,
  TypstStatus,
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
  /** Resolved Typst path from any trusted source, or null. Kept for recovery and legacy callers. */
  bundledTypst(): Promise<string | null>;
  /** Where Typst was found (or why not). */
  typstStatus(): Promise<TypstStatus>;
  /** Save a vetted Typst location in the app settings; null clears it. Rejects with the reason. */
  setTypstPath(path: string | null): Promise<TypstStatus>;
  pdfPublishingStatus(): Promise<PdfPublishingStatus>;
  enablePdfPublishing(): Promise<EnablePdfResult>;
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
  saveDraftPdf(path: string, bytes: number[]): Promise<string>;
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
  // Candidate approval governance
  captureCandidate(path: string, number: number, expected: number[], actor: string): Promise<number[]>;
  candidateDigest(id: string, number: number): Promise<number[]>;
  withdrawCandidate(id: string, number: number, actor: string, reason: string): Promise<CandidateWithdrawal>;
  supersedeCandidate(id: string, number: number, successor: number, actor: string): Promise<CandidateSupersession>;
  candidateWithdrawal(id: string, number: number): Promise<CandidateWithdrawal | null>;
  candidateSupersession(id: string, number: number): Promise<CandidateSupersession | null>;
  approvedSnapshot(id: string, number: number): Promise<[ApprovalCandidate, FinalApproval]>;
  // Document move, rename and move recovery
  movePreflight(from: string, to: string, expected: number[]): Promise<MovePreflight>;
  moveUnlinkedDocument(id: string, from: string, to: string, expected: number[]): Promise<Snapshot>;
  resumeRenameDocument(from: string, to: string, expected: number[]): Promise<Snapshot>;
  linkedMovePreview(from: string, to: string, expected: number[]): Promise<[LinkedMovePlan, string]>;
  reserveLinkedMove(id: string, from: string, to: string, expected: number[], previewDigest: string): Promise<void>;
  executeLinkedMove(id: string): Promise<Snapshot>;
  listMoveRecords(): Promise<[string, MoveRecord, MoveRecordStatus][]>;
  retryMove(id: string): Promise<Snapshot>;
  listLinkedMigrations(): Promise<string[]>;
  inspectLinkedMove(id: string): Promise<[string, LinkedMoveArtifactState][]>;
  migrationProgress(id: string): Promise<string[]>;
  resumeLinkedMove(id: string): Promise<void>;
  rollbackLinkedMove(id: string): Promise<void>;
  acknowledgeMigration(id: string): Promise<void>;
  // Raster assets
  importDocumentAsset(path: string, bytes: number[]): Promise<string>;
  // Register and published review dashboard
  documentRegister(): Promise<string>;
  publishedReviews(today: string): Promise<PublishedReviewEntry[]>;
  // Batch & theme-only rebuild publishing
  listProfiles(): Promise<OutputProfile[]>;
  createProfile(profile: OutputProfile): Promise<void>;
  currentImpact(): Promise<PublicationImpactReport[]>;
  publicationPrepare(id: string, profile: string, theme: string, selection: PublicationSelection[], renderer: string | null): Promise<PublicationJournal>;
  publicationRebuild(previous: string, id: string, theme: string, renderer: string | null): Promise<void>;
  publicationPlan(id: string): Promise<PublicationJournal>;
  publicationStageHtml(id: string, name: string, theme: string): Promise<void>;
  publicationStagePdf(id: string, name: string, theme: string, renderer: string): Promise<void>;
  publicationSeal(id: string): Promise<void>;
  publicationArchive(id: string): Promise<void>;
  publicationReady(id: string, renderer: string | null): Promise<void>;
  publicationCommit(id: string, renderer: string | null): Promise<void>;
  publicationAbort(id: string): Promise<void>;
  publicationManifestChanges(previous: string, id: string): Promise<ManifestChange[]>;
  lifecycleReserve(previous: string, id: string, allowRemoval: boolean, renderer: string | null): Promise<void>;
  lifecycleApply(id: string, rollback: boolean, allowRemoval: boolean, renderer: string | null): Promise<void>;
  publicationReplacementCheck(previous: string, id: string, renderer: string | null): Promise<void>;
  publicationReplacementReserve(previous: string, id: string, renderer: string | null): Promise<void>;
  publicationReplacementExecute(id: string, renderer: string | null): Promise<void>;
  publicationRestoreMissing(id: string, name: string, renderer: string | null): Promise<void>;
  // Reference lookup and metadata diagnostics
  resolveDocumentReference(id: string): Promise<DocumentReference>;
  metadataDiagnostics(path: string): Promise<MetadataDiagnostic[]>;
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
    const r = await tauriApi.bundledTypst();
    if (kind === 'commit_started') return invoke('publication_resume', { id, renderer: r });
    if (kind === 'lifecycle') return invoke('lifecycle_apply', { id, rollback: false, allowRemoval: false, renderer: r });
    if (kind === 'replacement') return invoke('publication_replacement_execute', { id, renderer: r });
    throw new Error('This publication has nothing to resume.');
  },
  rollBackInterrupted: async ({ transaction_id: id, kind }) => {
    const r = await tauriApi.bundledTypst();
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
  typstStatus: () => invoke('typst_status'),
  setTypstPath: (path) => invoke('set_typst_path', { path }),
  pdfPublishingStatus: () => invoke('pdf_publishing_status'),
  enablePdfPublishing: () => invoke('enable_pdf_publishing'),
  listThemes: () => invoke('list_themes'),
  createTheme: (id, yaml) => invoke('create_theme', { id, yaml }),
  themeDigest: (id) => invoke('theme_digest', { id }),
  replaceTheme: (id, expected, yaml) => invoke('replace_theme', { id, expected, yaml }),
  draftPreview: (path, theme) => invoke('draft_preview', { path, theme }),
  draftPdf: (path, theme, executable) => invoke('draft_pdf', { path, theme, executable }),
  saveDraftPdf: (path, bytes) => invoke('save_draft_pdf', { path, bytes }),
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
  captureCandidate: (path, number, expected, actor) => invoke('capture_candidate', { path, number, expected, actor }),
  candidateDigest: (id, number) => invoke('candidate_digest', { id, number }),
  withdrawCandidate: (id, number, actor, reason) => invoke('withdraw_candidate', { id, number, actor, reason }),
  supersedeCandidate: (id, number, successor, actor) => invoke('supersede_candidate', { id, number, successor, actor }),
  candidateWithdrawal: (id, number) => invoke('candidate_withdrawal', { id, number }),
  candidateSupersession: (id, number) => invoke('candidate_supersession', { id, number }),
  approvedSnapshot: (id, number) => invoke('approved_snapshot', { id, number }),
  movePreflight: (from, to, expected) => invoke('move_preflight', { from, to, expected }),
  moveUnlinkedDocument: (id, from, to, expected) => invoke('move_unlinked_document', { id, from, to, expected }),
  resumeRenameDocument: (from, to, expected) => invoke('resume_rename_document', { from, to, expected }),
  linkedMovePreview: (from, to, expected) => invoke('linked_move_preview', { from, to, expected }),
  reserveLinkedMove: (id, from, to, expected, previewDigest) => invoke('reserve_linked_move', { id, from, to, expected, previewDigest }),
  executeLinkedMove: (id) => invoke('execute_linked_move', { id }),
  listMoveRecords: () => invoke('list_move_records'),
  retryMove: (id) => invoke('retry_move', { id }),
  listLinkedMigrations: () => invoke('list_linked_migrations'),
  inspectLinkedMove: (id) => invoke('inspect_linked_move', { id }),
  migrationProgress: (id) => invoke('migration_progress', { id }),
  resumeLinkedMove: (id) => invoke('resume_linked_move', { id }),
  rollbackLinkedMove: (id) => invoke('rollback_linked_move', { id }),
  acknowledgeMigration: (id) => invoke('acknowledge_migration', { id }),
  importDocumentAsset: (path, bytes) => invoke('import_document_asset', { path, bytes }),
  documentRegister: () => invoke('document_register'),
  publishedReviews: (today) => invoke('published_reviews', { today }),
  listProfiles: () => invoke('list_profiles'),
  createProfile: (profile) => invoke('create_profile', { profile }),
  currentImpact: () => invoke('current_impact'),
  publicationPrepare: (id, profile, theme, selection, renderer) => invoke('publication_prepare', { id, profile, theme, selection, renderer }),
  publicationRebuild: (previous, id, theme, renderer) => invoke('publication_rebuild', { previous, id, theme, renderer }),
  publicationPlan: (id) => invoke('publication_plan', { id }),
  publicationStageHtml: (id, name, theme) => invoke('publication_stage_html', { id, name, theme }),
  publicationStagePdf: (id, name, theme, renderer) => invoke('publication_stage_pdf', { id, name, theme, renderer }),
  publicationSeal: (id) => invoke('publication_seal', { id }),
  publicationArchive: (id) => invoke('publication_archive', { id }),
  publicationReady: (id, renderer) => invoke('publication_ready', { id, renderer }),
  publicationCommit: (id, renderer) => invoke('publication_commit', { id, renderer }),
  publicationAbort: (id) => invoke('publication_abort', { id }),
  publicationManifestChanges: (previous, id) => invoke('publication_manifest_changes', { previous, id }),
  lifecycleReserve: (previous, id, allowRemoval, renderer) => invoke('lifecycle_reserve', { previous, id, allowRemoval, renderer }),
  lifecycleApply: (id, rollback, allowRemoval, renderer) => invoke('lifecycle_apply', { id, rollback, allowRemoval, renderer }),
  publicationReplacementCheck: (previous, id, renderer) => invoke('publication_replacement_check', { previous, id, renderer }),
  publicationReplacementReserve: (previous, id, renderer) => invoke('publication_replacement_reserve', { previous, id, renderer }),
  publicationReplacementExecute: (id, renderer) => invoke('publication_replacement_execute', { id, renderer }),
  publicationRestoreMissing: (id, name, renderer) => invoke('publication_restore_missing', { id, name, renderer }),
  resolveDocumentReference: (id) => invoke('resolve_document_reference', { id }),
  metadataDiagnostics: (path) => invoke('metadata_diagnostics', { path }),
};

export const ApiContext = createContext<Api>(tauriApi);
export const useApi = () => useContext(ApiContext);
