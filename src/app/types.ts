// Shapes returned by the Rust core. Field names follow serde (snake_case).
export type DocState = 'draft' | 'awaiting_approval' | 'approved' | 'published';
export type ReviewStatus = 'missing' | 'invalid' | 'overdue' | 'due_today' | 'upcoming';

export type DocumentSummary = {
  path: string;
  id: string | null;
  title: string;
  collection: string | null;
  owner: string | null;
  review_date: string | null;
  review_status: ReviewStatus;
  state: DocState;
  checkpoint: number | null;
  edited_since_checkpoint: boolean;
  last_edited_unix: number;
  live_version: number | null;
  live_revision: number | null;
  published_count: number;
  next_version: number;
  duplicate_id: boolean;
  problem: string | null;
};

export type StaffFileState = 'missing' | 'matching' | 'conflicting';
export type PublishedFile = { output_name: string; path: string; state: StaffFileState };
export type PublishedDocument = {
  id: string;
  title: string;
  collection: string | null;
  owner: string | null;
  review_date: string | null;
  review_status: ReviewStatus;
  revision: number;
  version: number;
  transaction_id: string;
  published_at_unix: number;
  files: PublishedFile[];
};

export type PublishPlan = {
  id: string;
  revision: number;
  version: number;
  previous_version: number | null;
  profile: string;
  formats: string[];
  files: string[];
  output_folder: string;
  replaces_existing: boolean;
  /** False when the workspace publishes PDFs but Typst was not found. */
  can_publish: boolean;
  pdf_unavailable_reason: PdfUnavailable | null;
  html: string;
};
export type PdfUnavailable = { kind: 'renderer_missing' | 'workspace_html_only' | 'other'; message: string };
export type TypstSource = 'bundled' | 'configured' | 'environment' | 'program_files' | 'none';
export type TypstStatus = {
  path: string | null;
  version: string | null;
  source: TypstSource;
  reason: string | null;
  configured: string | null;
  rejected: string[];
};
export type EnablePdfChange = 'already_enabled' | 'created' | 'upgraded' | 'forked' | 'migrated';
export type PdfPublishingStatus = { profile: string; formats: string[]; published_documents: number; next_step: EnablePdfChange };
export type EnablePdfResult = { profile: string; change: EnablePdfChange; transaction_id: string | null; files: string[] };
export type PublishResult = {
  transaction_id: string;
  id: string;
  revision: number;
  version: number;
  previous_version: number | null;
  files: string[];
  output_folder: string;
};
export type PublishOptions = { brand?: string | null; renderer?: string | null; profile?: string | null; theme?: string | null };

export type Snapshot = { text: string; hash: number[] };
export type WorkspaceStatus = { name: string; source: string; output: string };
export type RecentWorkspace = { name: string; source: string; output: string };
export type CollectionEntry = { id: string; schema: { name: string; required_metadata: string[]; review_interval_months: number } };
export type Revision = { id: string; number: number; hash: number[]; summary: string; source: string };
export type Change = { line: number; before: string | null; after: string | null };
export type InterruptedKind = 'prepared' | 'commit_started' | 'lifecycle' | 'replacement';
/** An unfinished publication transaction reported by the core. stage is the private staging check. */
export type InterruptedPublication = {
  transaction_id: string;
  kind: InterruptedKind;
  profile: string | null;
  files: string[];
  stage: 'missing' | 'incomplete' | 'verified' | 'invalid' | null;
  can_resume: boolean;
  can_roll_back: boolean;
  problem: string | null;
};
export type RecoveryReport = { record: string; path: string; status: string; replacement_hash: number[] | null };

export type ThemeTokens = {
  brand?: string | null;
  accent?: string | null;
  body_size?: number | null;
  heading_size?: number | null;
  alert_accents?: Record<string, string>;
  container_accents?: Record<string, string>;
  boxes?: Record<string, { background?: string | null; border_pt?: number | null; padding_pt?: number | null }>;
};
export type ThemeConfig = { schema_version: number; extends?: string | null; tokens: ThemeTokens };
export type DraftPreview = { source_hash: number[]; html: string; typst: string };

export type CustomTemplate = { schema_version: number; name: string; body: string };

export type BackupEntry = { path: string; size: number; hash: number[] };
export type BackupManifest = { schema_version: number; entries: BackupEntry[] };
export type BackupInspection = 'incomplete' | 'verified' | 'invalid';

export type ConversionReview = { digest: number[]; markdown: string; warnings: string[]; assets: string[] };

export type AutomationTrigger = 'manual' | 'review_due';
export type RunOutcome = 'succeeded' | 'failed';
export type AttemptInspection = { attempt: number; state: 'interrupted' | 'succeeded' | 'failed' };
export type PublishedReviewEntry = {
  transaction_id: string;
  document_id: string;
  revision: number;
  title: string;
  review_date: string | null;
  status: ReviewStatus;
};

export type PinnedDependency = { path: string; bytes: number[]; hash: number[] };
export type ApprovalCandidate = {
  schema_version: number;
  id: string;
  number: number;
  source_path: string;
  source: string;
  hash: number[];
  approver: string;
  captured_at_unix: number;
  dependencies: PinnedDependency[];
};
export type FinalApproval = {
  schema_version: number;
  id: string;
  number: number;
  source_hash: number[];
  candidate_hash: number[];
  actor: string;
  approved_at_unix: number;
};
export type CandidateWithdrawal = {
  schema_version: number;
  id: string;
  number: number;
  hash: number[];
  actor: string;
  reason: string;
  withdrawn_at_unix: number;
};
export type CandidateSupersession = {
  schema_version: number;
  id: string;
  number: number;
  hash: number[];
  successor: number;
  successor_hash: number[];
  actor: string;
  recorded_at_unix: number;
};

export type MovePreflight = { from: string; to: string; blockers: string[]; scanned: number };
export type ReferenceRewrite = { document: string; expected: number[]; original: string; proposed: string };
export type LinkedMovePlan = { from: string; to: string; rewrites: ReferenceRewrite[]; blockers: string[] };
export type MoveRecord = { from: string; to: string; hash: number[] };
export type MoveRecordStatus = 'SourceOnly' | 'DestinationOnly' | 'BothMatching' | 'Conflict';
export type LinkedMoveArtifactState = 'Original' | 'Migrated' | 'Absent' | 'Conflict';

export type OutputProfile = { schema_version: number; name: string; pdf: boolean; html: boolean };
export type PublicationSelection = { id: string; revision: number };
export type PublicationEntry = { id: string; revision: number; source_hash: number[]; output_name: string; output_hash: number[] };
export type PublicationManifest = { schema_version: number; profile: string; entries: PublicationEntry[] };
export type PublicationStage = 'prepared' | 'staged' | 'committed' | 'aborted';
export type PublicationJournal = { schema_version: number; transaction_id: string; manifest: PublicationManifest; stage: PublicationStage };
export type DependencyChangeKind = 'added' | 'removed' | 'modified';
export type DependencyChange = { path: string; kind: DependencyChangeKind };
export type ApprovedDependencyImpact = {
  document_id: string;
  revision: number;
  output_name: string;
  changes: DependencyChange[];
  requires_review: boolean;
  error: string | null;
};
export type PublicationImpactReport = { transaction_id: string; artifacts: ApprovedDependencyImpact[]; error: string | null };
export type ManifestChangeKind = 'added' | 'removed' | 'unchanged' | 'changed' | 'identity_conflict' | 'downgrade';
export type ManifestChange = { output_name: string; kind: ManifestChangeKind; previous_hash: number[] | null; next_hash: number[] | null };

export type DocumentReference = { id: string; path: string; title: string };
export type MetadataDiagnostic = { field: string; code: string; message: string };

