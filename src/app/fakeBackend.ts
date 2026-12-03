// In-memory stand-in for the Rust core. It follows the same derived-state and version rules
// (docs/DECISIONS.md ADR-015) so UI tests and browser previews behave like the desktop app.
// All sample content is synthetic.
import { parse } from 'yaml';
import type { Api } from './api';
import type {
  AttemptInspection,
  AutomationTrigger,
  BackupInspection,
  BackupManifest,
  Change,
  CollectionEntry,
  ConversionReview,
  CustomTemplate,
  DocState,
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
  ReviewStatus,
  Revision,
  RunOutcome,
  Snapshot,
  ThemeConfig,
  WorkspaceStatus,
} from './types';
import { daysUntil } from './labels';

type Doc = { text: string; edited: number; checkpoint: string | null; requested: boolean; approved: boolean };
type Version = { id: string; text: string; version: number; at: number };
type StoredAutomation = { id: string; trigger: AutomationTrigger; actions: string[]; max_retries: number; yaml: string };

const hashOf = (text: string): number[] => {
  let h = 2166136261;
  const out: number[] = [];
  for (let round = 0; round < 32; round += 1) {
    for (let i = 0; i < text.length; i += 1) h = Math.imul(h ^ text.charCodeAt(i), 16777619) >>> 0;
    h = Math.imul(h ^ round, 16777619) >>> 0;
    out.push(h & 255);
  }
  return out;
};
const same = (a: number[], b: number[]) => a.length === b.length && a.every((v, i) => v === b[i]);

function field(text: string, key: string): string | null {
  const front = /^---\r?\n([\s\S]*?)\r?\n---/.exec(text)?.[1] ?? '';
  const line = front.split(/\r?\n/).find((l) => l.startsWith(`${key}:`));
  if (!line) return null;
  const raw = line.slice(key.length + 1).trim();
  try {
    return raw.startsWith('"') ? (JSON.parse(raw) as string) : raw;
  } catch {
    return raw;
  }
}

export function sampleSource(id: string, title: string, collection: string, review: string | null, body: string, owner = 'Practice manager') {
  return `---\nid: ${id}\ntitle: ${title}\ncollection: ${collection}\nowner: ${owner}\n${review ? `review_date: ${review}\n` : ''}---\n\n${body}`;
}

export type FakeOptions = { today?: string; failNextSave?: boolean };

const validId = (id: string) => /^[a-z0-9_-]{1,80}$/.test(id);

function parseThemeYaml(yaml: string): ThemeConfig {
  const parsed = parse(yaml) as ThemeConfig | null;
  if (!parsed || parsed.schema_version !== 1 || !parsed.tokens || typeof parsed.tokens !== 'object') {
    throw new Error('Invalid theme tokens');
  }
  const t = parsed.tokens;
  if (t.brand !== undefined && t.brand !== null && !String(t.brand).trim()) throw new Error('Invalid theme tokens');
  if (t.accent !== undefined && t.accent !== null && !/^#[0-9a-fA-F]{6}$/.test(t.accent)) throw new Error('Invalid theme tokens');
  if (t.body_size !== undefined && t.body_size !== null && (t.body_size < 8 || t.body_size > 24)) throw new Error('Invalid theme tokens');
  if (t.heading_size !== undefined && t.heading_size !== null && (t.heading_size < 10 || t.heading_size > 48)) throw new Error('Invalid theme tokens');
  return parsed;
}

export class FakeBackend implements Api {
  docs = new Map<string, Doc>();
  versions: Version[] = [];
  private versionsById = new Map<string, Version[]>();
  revisions_: Record<string, Revision[]> = {};
  collections_: CollectionEntry[] = [{ id: 'clinical', schema: { name: 'Clinical care', required_metadata: [], review_interval_months: 12 } }];
  recent: RecentWorkspace[] = [];
  open: WorkspaceStatus | null = null;
  calls: string[] = [];
  clock = 1_765_000_000;
  externalWrites = 0;
  today: string;
  themes = new Map<string, string>();
  customTemplates = new Map<string, CustomTemplate>();
  customDefaults = new Map<string, string>();
  backups = new Map<string, { state: BackupInspection; entries: BackupManifest['entries'] }>();
  automations = new Map<string, StoredAutomation>();
  automationAttempts = new Map<string, AttemptInspection[]>();
  pendingConversion: ConversionReview | null = null;
  recoveryOriginals = new Map<string, string>();
  typstPath: string | null = null;

  constructor(options: FakeOptions = {}) {
    this.today = options.today ?? '2026-12-02';
  }

  private pushVersion(v: Version) {
    this.versions.push(v);
    let list = this.versionsById.get(v.id);
    if (!list) {
      list = [];
      this.versionsById.set(v.id, list);
    }
    list.push(v);
  }

  seed(path: string, text: string, state: DocState = 'draft') {
    this.docs.set(path, { text, edited: (this.clock += 60), checkpoint: null, requested: false, approved: false });
    const id = field(text, 'id') ?? path;
    if (state !== 'draft') {
      const doc = this.docs.get(path)!;
      doc.checkpoint = text;
      doc.requested = true;
      if (state === 'approved' || state === 'published') doc.approved = true;
      if (state === 'published') {
        const current = this.versionsById.get(id)?.length ?? 0;
        this.pushVersion({ id, text, version: current + 1, at: this.clock });
      }
    }
    return this;
  }

  seedRecovery(record: string, path: string, original: string, status: 'ReplacementPresent' | 'OriginalPresent' | 'Diverged' = 'ReplacementPresent') {
    const doc = this.docs.get(path);
    const replacement_hash = doc ? hashOf(doc.text) : null;
    this.recoveryOriginals.set(record, original);
    this.interrupted = [...this.interrupted.filter((r) => r.record !== record), { record, path, status, replacement_hash }];
    return this;
  }

  /** Simulates another program changing the working file. */
  editExternally(path: string, text: string) {
    const doc = this.docs.get(path)!;
    doc.text = text;
    doc.edited = this.clock += 60;
    this.externalWrites += 1;
  }

  private log(name: string) {
    this.calls.push(name);
  }
  private doc(path: string) {
    const doc = this.docs.get(path);
    if (!doc) throw new Error('Document not found');
    return doc;
  }
  private check(path: string, expected: number[]) {
    const doc = this.doc(path);
    if (!same(hashOf(doc.text), expected)) throw new Error('Document changed externally');
    return doc;
  }
  private liveOf(id: string | null) {
    const list = id ? (this.versionsById.get(id) ?? []) : [];
    return { list, latest: list.at(-1) ?? null };
  }
  private stateOf(doc: Doc, id: string | null): DocState {
    const { latest } = this.liveOf(id);
    if (doc.checkpoint !== doc.text) return 'draft';
    if (latest && latest.text === doc.text) return 'published';
    if (doc.approved) return 'approved';
    if (doc.requested) return 'awaiting_approval';
    return 'draft';
  }
  private summary(path: string, today: string): DocumentSummary {
    const doc = this.doc(path);
    const id = field(doc.text, 'id');
    const { list, latest } = this.liveOf(id);
    const reviewDate = field(doc.text, 'review_date');
    const days = daysUntil(today, reviewDate);
    const review: ReviewStatus = !reviewDate ? 'missing' : days === null ? 'invalid' : days < 0 ? 'overdue' : days === 0 ? 'due_today' : 'upcoming';
    return {
      path,
      id,
      title: field(doc.text, 'title') ?? path,
      collection: field(doc.text, 'collection'),
      owner: field(doc.text, 'owner'),
      review_date: reviewDate,
      review_status: review,
      state: this.stateOf(doc, id),
      checkpoint: doc.checkpoint === null ? null : 1,
      edited_since_checkpoint: doc.checkpoint !== doc.text,
      last_edited_unix: doc.edited,
      live_version: latest?.version ?? null,
      live_revision: latest ? latest.version : null,
      published_count: list.length,
      next_version: list.length + 1,
      duplicate_id: false,
      problem: null,
    };
  }

  async status() {
    return this.open;
  }
  async recentWorkspaces() {
    return this.recent;
  }
  async rememberWorkspace(w: RecentWorkspace) {
    this.recent = [w, ...this.recent.filter((r) => r.source !== w.source)];
  }
  async forgetWorkspace(source: string) {
    this.recent = this.recent.filter((r) => r.source !== source);
  }
  async openWorkspace(source: string, output: string) {
    this.log('open');
    this.open = { name: this.open?.name ?? 'Synthetic Clinic', source, output };
    return 'Workspace opened';
  }
  async initialiseWorkspace(source: string, output: string, name: string) {
    this.open = { name, source, output };
    return 'Workspace created';
  }
  async closeWorkspace() {
    this.open = null;
  }
  async summaries(today: string) {
    return [...this.docs.keys()].map((p) => this.summary(p, today)).sort((a, b) => b.last_edited_unix - a.last_edited_unix);
  }
  async published(today: string): Promise<PublishedDocument[]> {
    const latest = new Map<string, Version>();
    for (const v of this.versions) latest.set(v.id, v);
    const pathById = new Map<string, string>();
    for (const p of this.docs.keys()) {
      const id = field(this.docs.get(p)!.text, 'id');
      if (id) pathById.set(id, p);
    }
    return [...latest.values()].map((v) => {
      const path = pathById.get(v.id) ?? v.id;
      const s = this.summary(path, today);
      return {
        id: v.id,
        title: field(v.text, 'title') ?? v.id,
        collection: field(v.text, 'collection'),
        owner: field(v.text, 'owner'),
        review_date: field(v.text, 'review_date'),
        review_status: s.review_status,
        revision: v.version,
        version: v.version,
        transaction_id: `tx-${v.id}-${v.version}`,
        published_at_unix: v.at,
        files: [
          { output_name: `${v.id}.html`, path: `${v.id}.html`, state: 'matching' as const },
          { output_name: `${v.id}.pdf`, path: `${v.id}.pdf`, state: 'matching' as const },
        ],
      };
    });
  }
  async collections() {
    return this.collections_;
  }
  async createCollection(id: string, name: string, months: number, requiredMetadata: string[] = []) {
    if (!validId(id)) throw new Error('Invalid collection ID');
    if (this.collections_.some((c) => c.id === id)) throw new Error('Collection already exists');
    this.collections_.push({ id, schema: { name, required_metadata: requiredMetadata, review_interval_months: months } });
  }
  async readDocument(path: string): Promise<Snapshot> {
    const doc = this.doc(path);
    return { text: doc.text, hash: hashOf(doc.text) };
  }
  failNextSave = false;
  async saveDocument(path: string, expected: number[], text: string): Promise<Snapshot> {
    this.log('save');
    if (this.failNextSave) {
      this.failNextSave = false;
      throw new Error('Disk is full');
    }
    const doc = this.check(path, expected);
    doc.text = text;
    doc.edited = this.clock += 60;
    return { text, hash: hashOf(text) };
  }
  async createPolicy(input: { path: string; id: string; title: string; collection: string; fields: Record<string, string> }) {
    if (!this.collections_.some((c) => c.id === input.collection)) throw new Error('Unknown collection');
    if (this.docs.has(input.path)) throw new Error('Document already exists');
    const customId = this.customDefaults.get(input.collection);
    const customBody = customId ? this.customTemplates.get(customId)?.body : undefined;
    const body = customBody ?? '## Purpose\n\n## Scope\n\n## Policy statement\n';
    const extra = Object.entries(input.fields).map(([k, v]) => `${k}: ${JSON.stringify(v)}\n`).join('');
    const text = `---\nid: ${input.id}\ntitle: ${JSON.stringify(input.title)}\ncollection: ${input.collection}\n${customId ? `template: ${customId}\n` : ''}${extra}---\n\n${body}${body.endsWith('\n') ? '' : '\n'}`;
    this.seed(input.path, text);
    return { text, hash: hashOf(text) };
  }
  async sendForApproval(path: string, expected: number[], reviewer: string) {
    this.log(`send:${reviewer}`);
    const doc = this.check(path, expected);
    if (/\]\(\.\/other\.md\)/.test(doc.text)) throw new Error('Unrenderable: relative link target is not published');
    doc.checkpoint = doc.text;
    doc.requested = true;
    doc.approved = false;
    const id = field(doc.text, 'id') ?? path;
    const list = (this.revisions_[id] ??= []);
    const h = hashOf(doc.text);
    const existing = list.find((r) => same(r.hash, h));
    if (existing) return existing.number;
    const rev = { id, number: list.length + 1, hash: h, summary: 'Sent for approval', source: doc.text };
    list.push(rev);
    return rev.number;
  }
  async approve(path: string, expected: number[], actor: string) {
    this.log(`approve:${actor}`);
    const doc = this.check(path, expected);
    if (!doc.requested || doc.checkpoint !== doc.text) throw new Error('Review is stale or returned');
    doc.approved = true;
    return 1;
  }
  async returnToDraft(path: string, expected: number[], reason: string) {
    this.log(`return:${reason}`);
    const doc = this.check(path, expected);
    doc.approved = false;
    doc.requested = false;
  }
  private plan(path: string, expected: number[], options: PublishOptions): PublishPlan {
    const doc = this.check(path, expected);
    const id = field(doc.text, 'id') ?? path;
    const { list } = this.liveOf(id);
    if (this.stateOf(doc, id) !== 'approved') throw new Error('Only an approved snapshot can be published');
    const formats = options.renderer ? ['html', 'pdf'] : ['html'];
    return {
      id,
      revision: 1,
      version: list.length + 1,
      previous_version: list.at(-1)?.version ?? null,
      profile: 'staff',
      formats,
      files: formats.map((f) => `${id}.${f}`),
      output_folder: this.open?.output ?? '',
      replaces_existing: list.length > 0,
      html: `<!doctype html><html lang="en-AU"><body><h1>${field(doc.text, 'title')}</h1><p>Preview of what staff will see.</p></body></html>`,
    };
  }
  async publishPlan(path: string, expected: number[], options: PublishOptions) {
    this.log('plan');
    return this.plan(path, expected, options);
  }
  async publish(path: string, expected: number[], options: PublishOptions): Promise<PublishResult> {
    this.log('publish');
    const plan = this.plan(path, expected, options);
    this.pushVersion({ id: plan.id, text: this.doc(path).text, version: plan.version, at: (this.clock += 60) });
    return {
      transaction_id: `tx-${plan.id}-${plan.version}`,
      id: plan.id,
      revision: plan.revision,
      version: plan.version,
      previous_version: plan.previous_version,
      files: plan.files,
      output_folder: plan.output_folder,
    };
  }
  async revisions(id: string) {
    return this.revisions_[id] ?? [];
  }
  async checkpoint(path: string, expected: number[], summary: string): Promise<Revision> {
    const doc = this.check(path, expected);
    const id = field(doc.text, 'id') ?? path;
    const list = (this.revisions_[id] ??= []);
    const revision = { id, number: list.length + 1, hash: hashOf(doc.text), summary, source: 'manual' };
    // Store the document text in source so restore and compare operate on full text, matching Rust revisions.
    revision.source = doc.text;
    list.push(revision);
    return revision;
  }
  async restoreCheckpoint(path: string, expected: number[], number: number): Promise<Snapshot> {
    const doc = this.check(path, expected);
    const id = field(doc.text, 'id') ?? path;
    const rev = (this.revisions_[id] ?? []).find((r) => r.number === number);
    if (rev) {
      doc.text = rev.source;
      doc.edited = this.clock += 60;
    }
    return { text: doc.text, hash: hashOf(doc.text) };
  }
  async compare(before: string, after: string): Promise<Change[]> {
    const a = before.split('\n');
    const b = after.split('\n');
    const out: Change[] = [];
    for (let i = 0; i < Math.max(a.length, b.length); i += 1) if (a[i] !== b[i]) out.push({ line: i + 1, before: a[i] ?? null, after: b[i] ?? null });
    return out;
  }
  opened: { path: string; reveal: boolean }[] = [];
  async openInShell(path: string, reveal: boolean) {
    this.opened.push({ path, reveal });
  }
  async bundledTypst() {
    return this.typstPath;
  }
  interruptedPubs: InterruptedPublication[] = [];
  async interruptedPublications() {
    this.log('interrupted_publications');
    return [...this.interruptedPubs];
  }
  failNextRecovery: string | null = null;
  private closeInterrupted(item: InterruptedPublication, action: string) {
    this.log(`${action}:${item.transaction_id}`);
    if (this.failNextRecovery) {
      const message = this.failNextRecovery;
      this.failNextRecovery = null;
      throw new Error(message);
    }
    this.interruptedPubs = this.interruptedPubs.filter((x) => x.transaction_id !== item.transaction_id);
  }
  async resumeInterrupted(item: InterruptedPublication) {
    if (!item.can_resume) throw new Error('This publication has nothing to resume.');
    this.closeInterrupted(item, 'resume');
  }
  async rollBackInterrupted(item: InterruptedPublication) {
    if (!item.can_roll_back) throw new Error('This publication cannot be rolled back once publishing has started.');
    this.closeInterrupted(item, 'roll_back');
  }
  interrupted: RecoveryReport[] = [];
  async recovery() {
    return this.interrupted;
  }
  async restoreRecovery(record: string, expected: number[]): Promise<Snapshot> {
    this.log(`restore_recovery:${record}`);
    const report = this.interrupted.find((r) => r.record === record);
    if (!report || !report.replacement_hash || !same(report.replacement_hash, expected)) {
      throw new Error('Recovery record does not match expected replacement');
    }
    const doc = this.check(report.path, expected);
    const original = this.recoveryOriginals.get(record);
    if (original === undefined) throw new Error('Recovery record original text is unavailable');
    const replaced = doc.text;
    doc.text = original;
    doc.edited = this.clock += 60;
    const nextHash = hashOf(original);
    report.status = 'OriginalPresent';
    const nextRecord = `before-${this.interrupted.length + 1}.yaml`;
    this.recoveryOriginals.set(nextRecord, replaced);
    this.interrupted = [...this.interrupted, { record: nextRecord, path: report.path, status: 'ReplacementPresent', replacement_hash: nextHash }];
    return { text: original, hash: nextHash };
  }

  // Branding
  async listThemes() {
    const out: Record<string, ThemeConfig> = {};
    for (const [id, yaml] of this.themes.entries()) out[id] = parseThemeYaml(yaml);
    return out;
  }
  async createTheme(id: string, yaml: string) {
    this.log(`create_theme:${id}`);
    if (!validId(id)) throw new Error('Invalid theme ID');
    if (this.themes.has(id)) throw new Error('Theme already exists');
    parseThemeYaml(yaml);
    this.themes.set(id, yaml);
  }
  async themeDigest(id: string) {
    const yaml = this.themes.get(id);
    if (!yaml) throw new Error('Missing theme');
    return hashOf(yaml);
  }
  async replaceTheme(id: string, expected: number[], yaml: string) {
    this.log(`replace_theme:${id}`);
    const existing = this.themes.get(id);
    if (!existing) throw new Error('Missing theme');
    if (!same(hashOf(existing), expected)) throw new Error('Theme changed');
    parseThemeYaml(yaml);
    this.themes.set(id, yaml);
  }
  async draftPreview(path: string, theme: string): Promise<DraftPreview> {
    const doc = this.doc(path);
    const yaml = this.themes.get(theme);
    if (!yaml) throw new Error('Missing theme');
    const parsed = parseThemeYaml(yaml);
    const title = field(doc.text, 'title') ?? path;
    return {
      source_hash: hashOf(doc.text),
      html: `<!doctype html><html lang="en-AU"><body style="font-size:${parsed.tokens.body_size ?? 11}pt"><header style="color:${parsed.tokens.accent ?? '#245b59'}">${parsed.tokens.brand ?? 'PolicyLoop'}</header><h1>${title}</h1></body></html>`,
      typst: `// Theme ${theme}\n= ${title}\n`,
    };
  }
  async draftPdf(_path: string, _theme: string, executable: string): Promise<number[]> {
    if (!executable.trim()) throw new Error('Trusted Typst executable required');
    return Array.from(new TextEncoder().encode('%PDF-1.7\n%%EOF\n'));
  }

  // Templates
  async listCustomTemplates() {
    return [...this.customTemplates.keys()].sort();
  }
  async customTemplateSnapshot(id: string): Promise<[CustomTemplate, number[]]> {
    const t = this.customTemplates.get(id);
    if (!t) throw new Error('Template not found');
    return [{ ...t }, hashOf(JSON.stringify(t))];
  }
  async createCustomTemplate(id: string, template: CustomTemplate) {
    this.log(`create_template:${id}`);
    if (!validId(id)) throw new Error('Invalid template ID');
    if (this.customTemplates.has(id)) throw new Error('Template already exists');
    if (template.schema_version !== 1 || !template.name.trim() || !template.body.trim() || template.body.trimStart().startsWith('---')) {
      throw new Error('Invalid custom template');
    }
    this.customTemplates.set(id, { ...template });
  }
  async replaceCustomTemplate(id: string, expected: number[], next: CustomTemplate) {
    this.log(`replace_template:${id}`);
    const existing = this.customTemplates.get(id);
    if (!existing) throw new Error('Template not found');
    if (!same(hashOf(JSON.stringify(existing)), expected)) throw new Error('Template changed externally');
    if (next.schema_version !== 1 || !next.name.trim() || !next.body.trim() || next.body.trimStart().startsWith('---')) {
      throw new Error('Invalid custom template');
    }
    this.customTemplates.set(id, { ...next });
  }
  async customDefault(collection: string) {
    if (!this.collections_.some((c) => c.id === collection)) throw new Error('Unknown collection');
    return this.customDefaults.get(collection) ?? null;
  }
  async setCustomDefault(collection: string, expected: string | null, next: string) {
    if (!this.customTemplates.has(next)) throw new Error('Template not found');
    const cur = await this.customDefault(collection);
    if (cur !== expected) throw new Error('Custom default changed');
    this.customDefaults.set(collection, next);
  }
  async clearCustomDefault(collection: string, expected: string) {
    const cur = await this.customDefault(collection);
    if (cur !== expected) throw new Error('Custom default changed');
    this.customDefaults.delete(collection);
  }

  // Backup & restore
  async backupWorkspace(destination: string): Promise<BackupManifest> {
    this.log(`backup:${destination}`);
    if (!destination.trim()) throw new Error('Missing export destination');
    if (this.open && (destination.startsWith(this.open.source) || destination.startsWith(this.open.output))) {
      throw new Error('Backup must be outside workspace roots');
    }
    if (this.backups.has(destination)) throw new Error('Existing export entry conflicts');
    const entries: BackupManifest['entries'] = [
      { path: 'workspace.yaml', size: 64, hash: hashOf('workspace.yaml') },
      ...[...this.docs.entries()].map(([p, d]) => ({ path: `content/${p}`, size: d.text.length, hash: hashOf(d.text) })),
    ];
    this.backups.set(destination, { state: 'verified', entries });
    return { schema_version: 1, entries };
  }
  async resumeBackupExport(destination: string): Promise<BackupManifest> {
    this.log(`resume_backup:${destination}`);
    const existing = this.backups.get(destination);
    if (!existing || existing.state !== 'incomplete') throw new Error('Export reservation mismatch');
    existing.state = 'verified';
    return { schema_version: 1, entries: existing.entries };
  }
  async verifyBackup(path: string) {
    const b = this.backups.get(path);
    if (!b || b.state !== 'verified') throw new Error('Invalid or incomplete backup');
    return b.entries.length;
  }
  async inspectBackup(path: string): Promise<BackupInspection> {
    const b = this.backups.get(path);
    if (!b) throw new Error('Invalid backup root');
    return b.state;
  }
  async reconcileBackup(path: string) {
    const b = this.backups.get(path);
    if (!b || b.state !== 'incomplete') throw new Error('Backup is not marked incomplete');
    b.state = 'verified';
  }
  async restoreBackup(backup: string, destination: string, staff: string) {
    this.log(`restore_backup:${backup}`);
    if (this.open) throw new Error('Close the workspace before restoring');
    if (!destination.trim() || !staff.trim()) throw new Error('Missing restore paths');
    if (destination === staff || destination === backup) throw new Error('Restore roots overlap');
    const b = this.backups.get(backup);
    if (!b || b.state !== 'verified') throw new Error('Invalid or incomplete backup');
  }
  async inspectRestoreTarget(backup: string, destination: string): Promise<[string, string][]> {
    const b = this.backups.get(backup);
    if (!b || b.state !== 'verified') throw new Error('Invalid or incomplete backup');
    if (!destination.trim()) throw new Error('Invalid restore target');
    return b.entries.map((e) => [e.path, 'matching']);
  }

  // DOCX import
  async convertDocxReview(bytes: number[], executable: string): Promise<ConversionReview> {
    this.log('convert_docx');
    if (!executable.trim()) throw new Error('Pandoc executable path is required');
    if (bytes.length < 4 || bytes[0] !== 0x50 || bytes[1] !== 0x4b) throw new Error('Invalid or oversized DOCX container');
    const markdown = '## Purpose\n\nConverted policy text.\n';
    const review: ConversionReview = {
      digest: hashOf(markdown),
      markdown,
      warnings: ['Review converted content against the original DOCX before saving.', 'Conversion is not approval or publication.'],
      assets: [],
    };
    this.pendingConversion = review;
    return review;
  }
  async acceptDocxReview(path: string, expected: number[], metadata: Record<string, string>): Promise<Snapshot> {
    this.log(`accept_docx:${path}`);
    if (!this.pendingConversion || !same(this.pendingConversion.digest, expected)) throw new Error('Conversion review changed or missing');
    if (!metadata.id?.trim() || !metadata.title?.trim() || !metadata.collection?.trim()) throw new Error('Document ID, title and collection are required');
    if (!this.collections_.some((c) => c.id === metadata.collection)) throw new Error('Unknown collection');
    if (this.docs.has(path)) throw new Error('Document already exists');
    const front = Object.entries(metadata).map(([k, v]) => `${k}: ${JSON.stringify(v)}\n`).join('');
    const text = `---\n${front}---\n\n${this.pendingConversion.markdown}`;
    this.pendingConversion = null;
    this.seed(path, text);
    return { text, hash: hashOf(text) };
  }
  async discardDocxReview() {
    this.pendingConversion = null;
  }

  // Automation
  async createAutomation(yaml: string) {
    this.log('create_automation');
    const a = parse(yaml) as { schema_version?: number; id?: string; trigger?: AutomationTrigger; actions?: string[]; max_retries?: number } | null;
    if (
      !a ||
      a.schema_version !== 1 ||
      !a.id ||
      !validId(a.id) ||
      (a.trigger !== 'manual' && a.trigger !== 'review_due') ||
      !Array.isArray(a.actions) ||
      a.actions.length === 0 ||
      a.actions.some((act) => !['validate', 'export_register', 'review_reminder'].includes(act)) ||
      (a.max_retries !== undefined && (a.max_retries < 0 || a.max_retries > 3))
    ) {
      throw new Error('Invalid automation configuration');
    }
    if (this.automations.has(a.id)) throw new Error('Automation already exists');
    this.automations.set(a.id, { id: a.id, trigger: a.trigger, actions: a.actions, max_retries: a.max_retries ?? 0, yaml });
  }
  async automationPlan(id: string, trigger: AutomationTrigger) {
    const a = this.automations.get(id);
    if (!a) throw new Error('Automation not found');
    const label: Record<string, string> = { validate: 'Validate', export_register: 'ExportRegister', review_reminder: 'ReviewReminder' };
    return a.trigger === trigger ? a.actions.map((x) => label[x] ?? x) : [];
  }
  async automationRun(id: string, key: string, trigger: AutomationTrigger, today: string): Promise<RunOutcome> {
    this.log(`automation_run:${id}:${key}`);
    const a = this.automations.get(id);
    if (!a) throw new Error('Automation not found');
    if (a.trigger !== trigger) throw new Error('Trigger does not match');
    if (!validId(key)) throw new Error('Invalid run identity');
    const storeKey = `${id}:${key}-${today}`;
    const existing = this.automationAttempts.get(storeKey) ?? [];
    if (existing.some((x) => x.state === 'succeeded')) return 'succeeded';
    this.automationAttempts.set(storeKey, [...existing, { attempt: existing.length, state: 'succeeded' }]);
    return 'succeeded';
  }
  async inspectBuiltinAttempts(id: string, key: string, today: string): Promise<AttemptInspection[]> {
    return [...(this.automationAttempts.get(`${id}:${key}-${today}`) ?? [])];
  }
  async publishedReminders(today: string): Promise<PublishedReviewEntry[]> {
    const pub = await this.published(today);
    return pub
      .filter((p) => p.review_status === 'overdue' || p.review_status === 'due_today')
      .map((p) => ({
        transaction_id: p.transaction_id,
        document_id: p.id,
        revision: p.revision,
        title: p.title,
        review_date: p.review_date,
        status: p.review_status,
      }));
  }
}

/** Synthetic workspace used by the browser preview and screenshots. */
export function demoBackend(): FakeBackend {
  const fake = new FakeBackend();
  const body = (n: string) => `## Purpose\n\nThis ${n} sets out how the practice works in a consistent, safe way.\n\n## Scope\n\nApplies to all staff.\n\n## Policy statement\n\n- Follow the documented steps.\n- Record exceptions.\n`;
  fake.seed('hand-hygiene.md', sampleSource('CLI-001', 'Hand hygiene', 'clinical', '2027-03-01', body('policy')), 'published');
  fake.seed('privacy.md', sampleSource('CLI-002', 'Privacy and confidentiality', 'clinical', '2026-11-20', body('policy')), 'published');
  fake.seed('consent.md', sampleSource('CLI-003', 'Client consent', 'clinical', '2026-12-15', body('policy')), 'awaiting_approval');
  fake.seed('incident.md', sampleSource('CLI-004', 'Incident reporting', 'clinical', '2027-05-01', body('procedure')), 'approved');
  fake.seed('complaints.md', sampleSource('CLI-005', 'Complaints handling', 'clinical', null, body('policy')));
  fake.seed('sharps.md', sampleSource('CLI-006', 'Sharps disposal', 'clinical', '2026-10-01', body('procedure')), 'published');
  fake.recent = [{ name: 'Synthetic Clinic', source: 'D:\\Policies\\Private', output: 'D:\\Policies\\Staff' }];
  void fake.createTheme('default', "schema_version: 1\ntokens:\n  brand: Synthetic Clinic\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18\n");
  return fake;
}
