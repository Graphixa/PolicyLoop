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
  html: string;
};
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
