// In-memory stand-in for the Rust core. It follows the same derived-state and version rules
// (docs/DECISIONS.md ADR-015) so UI tests and browser previews behave like the desktop app.
// All sample content is synthetic.
import { parse } from 'yaml';
import type { Api } from './api';
import type {
  ApprovalCandidate,
  ApprovedDependencyImpact,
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
  DependencyChange,
  DocState,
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
  PinnedDependency,
  PublicationEntry,
  PublicationImpactReport,
  PublicationJournal,
  PublicationSelection,
  PublishedDocument,
  PublishedReviewEntry,
  PublishOptions,
  PublishPlan,
  PublishResult,
  EnablePdfChange,
  EnablePdfResult,
  PdfPublishingStatus,
  TypstStatus,
  RecentWorkspace,
  RecoveryReport,
  ReferenceRewrite,
  ReviewStatus,
  Revision,
  RunOutcome,
  Snapshot,
  StaffFileState,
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

const hashBytes = (bytes: number[]): number[] => {
  let h = 2166136261;
  const out: number[] = [];
  for (let round = 0; round < 32; round += 1) {
    for (let i = 0; i < bytes.length; i += 1) h = Math.imul(h ^ bytes[i], 16777619) >>> 0;
    h = Math.imul(h ^ round, 16777619) >>> 0;
    out.push(h & 255);
  }
  return out;
};

const hexOf = (bytes: number[]) => bytes.map((b) => b.toString(16).padStart(2, '0')).join('');

const reviewStatusFor = (today: string, reviewDate: string | null): ReviewStatus => {
  if (!reviewDate) return 'missing';
  const days = daysUntil(today, reviewDate);
  if (days === null) return 'invalid';
  if (days < 0) return 'overdue';
  if (days === 0) return 'due_today';
  return 'upcoming';
};

const parentDir = (p: string) => (p.includes('/') ? p.slice(0, p.lastIndexOf('/')) : '');

const normalizeContentPath = (raw: string): string => {
  const norm = raw.trim().replace(/\\/g, '/').replace(/^\/+/, '');
  if (!norm || norm.includes('..') || norm.endsWith('/') || !norm.endsWith('.md')) throw new Error('Invalid document path');
  const segments = norm.split('/');
  for (const s of segments) {
    if (!s || s === '.' || /^(?:CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\.|$)/i.test(s) || /[<>:"|?*\u0000-\u001f]/.test(s)) {
      throw new Error('Invalid document path component');
    }
  }
  return norm;
};

const resolveRelativeFromDoc = (docPath: string, rel: string): string | null => {
  if (/^[a-z]+:/i.test(rel) || rel.startsWith('#') || rel.startsWith('/')) return null;
  const baseParts = ('content/' + docPath).split('/');
  baseParts.pop();
  for (const part of rel.split('/')) {
    if (!part || part === '.') continue;
    if (part === '..') {
      if (baseParts.length === 0) return null;
      baseParts.pop();
    } else {
      baseParts.push(part);
    }
  }
  return baseParts.join('/');
};

const relativeFromTo = (fromDocPath: string, toWorkspacePath: string): string => {
  const fromParts = ('content/' + parentDir(fromDocPath)).split('/').filter(Boolean);
  const toParts = toWorkspacePath.split('/').filter(Boolean);
  let i = 0;
  while (i < fromParts.length && i < toParts.length && fromParts[i] === toParts[i]) i += 1;
  const up = Array(fromParts.length - i).fill('..');
  const down = toParts.slice(i);
  const rel = [...up, ...down].join('/');
  return rel.startsWith('.') ? rel : `./${rel}`;
};

const csvCell = (value: string): string => {
  const neutralized = /^[=+\-@\t\r\n]/.test(value) ? `'${value}` : value;
  return /[",\r\n]/.test(neutralized) ? `"${neutralized.replace(/"/g, '""')}"` : neutralized;
};

type StoredCandidate = ApprovalCandidate & { digest: number[] };
type StoredPublication = {
  journal: PublicationJournal;
  theme: string;
  staged: Map<string, number[]>;
  sealed: boolean;
  archived: boolean;
  ready: boolean;
  committed: boolean;
  aborted: boolean;
  previous?: string;
  kind?: 'new' | 'lifecycle' | 'replacement';
  allowRemoval?: boolean;
};
type StoredLinkedMigration = {
  from: string;
  to: string;
  expected: number[];
  plan: LinkedMovePlan;
  digest: string;
  states: [string, LinkedMoveArtifactState][];
  progress: string[];
};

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

type FakeOptions = { today?: string; failNextSave?: boolean };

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
  candidates = new Map<string, StoredCandidate>();
  approvals = new Map<string, FinalApproval>();
  withdrawals = new Map<string, CandidateWithdrawal>();
  supersessions = new Map<string, CandidateSupersession>();
  returnedRevs = new Set<string>();
  assets = new Map<string, number[]>();
  moveRecords = new Map<string, { record: MoveRecord; status: MoveRecordStatus }>();
  linkedMigrations = new Map<string, StoredLinkedMigration>();
  profiles = new Map<string, OutputProfile>();
  publications = new Map<string, StoredPublication>();
  currentPubIds: string[] = [];
  staffFiles = new Map<string, number[]>();

  constructor(options: FakeOptions = {}) {
    this.today = options.today ?? '2026-12-02';
  }

  private revKey(id: string, number: number) {
    return `${id}:${number}`;
  }

  private renderFakeHtml(text: string, theme: string): number[] {
    const title = field(text, 'title') ?? 'Document';
    const rawTheme = this.themes.get(theme);
    const parsed = rawTheme ? parseThemeYaml(rawTheme) : null;
    const brand = parsed?.tokens.brand ?? this.open?.name ?? 'PolicyLoop';
    const accent = parsed?.tokens.accent ?? '#245b59';
    const html = `<!doctype html><html lang="en-AU"><body style="color:${accent}"><header>${brand}</header><h1>${title}</h1></body></html>`;
    return Array.from(new TextEncoder().encode(html));
  }

  private renderFakePdf(text: string, theme: string): number[] {
    const title = field(text, 'title') ?? 'Document';
    const rawTheme = this.themes.get(theme);
    const parsed = rawTheme ? parseThemeYaml(rawTheme) : null;
    const brand = parsed?.tokens.brand ?? this.open?.name ?? 'PolicyLoop';
    return Array.from(new TextEncoder().encode(`%PDF-1.7\n%${brand}|${theme}|${title}\n%%EOF\n`));
  }

  private discoverDeps(docPath: string, text: string): PinnedDependency[] {
    const pins = new Map<string, PinnedDependency>();
    const imgMatches = text.matchAll(/!\[[^\]]*\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g);
    for (const m of imgMatches) {
      const resolved = resolveRelativeFromDoc(docPath, m[1]);
      if (resolved && resolved.startsWith('assets/')) {
        const bytes = this.assets.get(resolved);
        if (!bytes) throw new Error(`Missing dependency asset: ${resolved}`);
        pins.set(resolved, { path: resolved, bytes: [...bytes], hash: hashBytes(bytes) });
      }
    }
    const incMatches = text.matchAll(/\{\{include:([^}\s]+)\}\}/g);
    for (const m of incMatches) {
      const target = m[1].replace(/^content\//, '');
      const compPath = `content/${target}`;
      const doc = this.docs.get(target);
      if (!doc) throw new Error(`Missing component: ${target}`);
      const bytes = Array.from(new TextEncoder().encode(doc.text));
      pins.set(compPath, { path: compPath, bytes, hash: hashBytes(bytes) });
    }
    return [...pins.values()].sort((a, b) => a.path.localeCompare(b.path));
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

  private isApprovalActive(id: string, number: number): boolean {
    const key = this.revKey(id, number);
    return (
      this.candidates.has(key) &&
      this.approvals.has(key) &&
      !this.returnedRevs.has(key) &&
      !this.withdrawals.has(key) &&
      !this.supersessions.has(key)
    );
  }

  private recordSeededPublished(id: string, revision: number, text: string) {
    if (!this.profiles.has('staff')) {
      this.profiles.set('staff', { schema_version: 1, name: 'staff', html: true, pdf: !!this.typstPath });
    }
    const profile = this.profiles.get('staff')!;
    const sourceHash = hashOf(text);
    const prevId = this.currentPubIds[0];
    const prevEntries = prevId ? [...(this.publications.get(prevId)?.journal.manifest.entries ?? [])].filter((e) => e.id !== id) : [];
    const newEntries: PublicationEntry[] = [];
    const htmlBytes = this.renderFakeHtml(text, 'default');
    newEntries.push({ id, revision, source_hash: sourceHash, output_name: `${id}.html`, output_hash: hashBytes(htmlBytes) });
    this.staffFiles.set(`${id}.html`, htmlBytes);
    if (profile.pdf) {
      const pdfBytes = this.renderFakePdf(text, 'default');
      newEntries.push({ id, revision, source_hash: sourceHash, output_name: `${id}.pdf`, output_hash: hashBytes(pdfBytes) });
      this.staffFiles.set(`${id}.pdf`, pdfBytes);
    }
    const entries = [...prevEntries, ...newEntries];
    const txId = `tx-seed-${this.publications.size + 1}`;
    const staged = new Map<string, number[]>();
    for (const e of entries) staged.set(e.output_name, this.staffFiles.get(e.output_name) ?? []);
    this.publications.set(txId, {
      journal: { schema_version: 1, transaction_id: txId, manifest: { schema_version: 1, profile: profile.name, entries }, stage: 'committed' },
      theme: 'default',
      staged,
      sealed: true,
      archived: true,
      ready: true,
      committed: true,
      aborted: false,
      previous: prevId,
      kind: prevId ? 'lifecycle' : 'new',
    });
    this.currentPubIds = [txId];
  }

  seed(path: string, text: string, state: DocState = 'draft') {
    this.docs.set(path, { text, edited: (this.clock += 60), checkpoint: null, requested: false, approved: false });
    const id = field(text, 'id') ?? path;
    if (state !== 'draft') {
      const doc = this.docs.get(path)!;
      doc.checkpoint = text;
      doc.requested = true;
      const list = (this.revisions_[id] ??= []);
      const h = hashOf(text);
      let rev = list.find((r) => same(r.hash, h));
      if (!rev) {
        rev = { id, number: list.length + 1, hash: h, summary: 'Sent for approval', source: text };
        list.push(rev);
      }
      if (state === 'approved' || state === 'published') {
        doc.approved = true;
        const key = this.revKey(id, rev.number);
        const candidate: StoredCandidate = {
          schema_version: 1,
          id,
          number: rev.number,
          source_path: `content/${path}`,
          source: text,
          hash: h,
          approver: 'Administrator',
          captured_at_unix: this.clock,
          dependencies: this.discoverDeps(path, text),
          digest: hashOf(`${id}:${rev.number}:${hexOf(h)}`),
        };
        this.candidates.set(key, candidate);
        this.approvals.set(key, {
          schema_version: 1,
          id,
          number: rev.number,
          source_hash: h,
          candidate_hash: candidate.digest,
          actor: 'Administrator',
          approved_at_unix: this.clock,
        });
      }
      if (state === 'published') {
        const current = this.versionsById.get(id)?.length ?? 0;
        this.pushVersion({ id, text, version: current + 1, at: this.clock });
        this.recordSeededPublished(id, rev.number, text);
      }
    }
    return this;
  }

  seedMoveRecord(id: string, from: string, to: string, hash: number[], status: MoveRecordStatus) {
    this.moveRecords.set(id, { record: { from, to, hash }, status });
    return this;
  }

  seedLinkedMigration(id: string, from: string, to: string, states: [string, LinkedMoveArtifactState][], progress: string[]) {
    const doc = this.docs.get(from);
    const expected = doc ? hashOf(doc.text) : hashOf(from);
    const plan: LinkedMovePlan = { from, to, rewrites: [], blockers: [] };
    this.linkedMigrations.set(id, { from, to, expected, plan, digest: hexOf(hashOf(JSON.stringify(plan))), states, progress });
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
  private latestRevFor(doc: Doc, id: string | null): Revision | null {
    if (!id) return null;
    const list = this.revisions_[id] ?? [];
    const h = hashOf(doc.text);
    for (let i = list.length - 1; i >= 0; i -= 1) if (same(list[i].hash, h)) return list[i];
    return list.at(-1) ?? null;
  }
  private stateOf(doc: Doc, id: string | null): DocState {
    const { latest } = this.liveOf(id);
    if (doc.checkpoint !== doc.text) return 'draft';
    if (latest && latest.text === doc.text) return 'published';
    const rev = this.latestRevFor(doc, id);
    if (rev && id && this.isApprovalActive(id, rev.number)) return 'approved';
    if (doc.requested && (!rev || !id || !this.returnedRevs.has(this.revKey(id, rev.number)))) return 'awaiting_approval';
    return 'draft';
  }
  private summary(path: string, today: string, duplicateCount = 1): DocumentSummary {
    const doc = this.doc(path);
    const id = field(doc.text, 'id');
    const { list, latest } = this.liveOf(id);
    const reviewDate = field(doc.text, 'review_date');
    const rev = this.latestRevFor(doc, id);
    return {
      path,
      id,
      title: field(doc.text, 'title') ?? path,
      collection: field(doc.text, 'collection'),
      owner: field(doc.text, 'owner'),
      review_date: reviewDate,
      review_status: reviewStatusFor(today, reviewDate),
      state: this.stateOf(doc, id),
      checkpoint: doc.checkpoint === null ? null : (rev?.number ?? 1),
      edited_since_checkpoint: doc.checkpoint !== doc.text,
      last_edited_unix: doc.edited,
      live_version: latest?.version ?? null,
      live_revision: latest ? latest.version : null,
      published_count: list.length,
      next_version: list.length + 1,
      duplicate_id: duplicateCount > 1,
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
    const idCounts = new Map<string, number>();
    for (const d of this.docs.values()) {
      const id = field(d.text, 'id');
      if (id) idCounts.set(id, (idCounts.get(id) ?? 0) + 1);
    }
    return [...this.docs.keys()]
      .map((p) => {
        const id = field(this.docs.get(p)!.text, 'id');
        return this.summary(p, today, id ? (idCounts.get(id) ?? 1) : 1);
      })
      .sort((a, b) => b.last_edited_unix - a.last_edited_unix);
  }
  async published(today: string): Promise<PublishedDocument[]> {
    const out = new Map<string, PublishedDocument>();
    for (const txId of this.currentPubIds) {
      const pub = this.publications.get(txId);
      if (!pub || !pub.committed) continue;
      for (const entry of pub.journal.manifest.entries) {
        const disk = this.staffFiles.get(entry.output_name);
        const state: StaffFileState = !disk ? 'missing' : same(hashBytes(disk), entry.output_hash) ? 'matching' : 'conflicting';
        const file = { output_name: entry.output_name, path: entry.output_name, state };
        const existing = out.get(entry.id);
        if (existing) {
          existing.files.push(file);
          continue;
        }
        const cand = this.candidates.get(this.revKey(entry.id, entry.revision));
        const liveList = this.versionsById.get(entry.id) ?? [];
        const version = liveList.length || 1;
        const source = cand?.source ?? liveList.at(-1)?.text ?? '';
        const reviewDate = source ? field(source, 'review_date') : null;
        out.set(entry.id, {
          id: entry.id,
          title: (source ? field(source, 'title') : null) ?? entry.id,
          collection: source ? field(source, 'collection') : null,
          owner: source ? field(source, 'owner') : null,
          review_date: reviewDate,
          review_status: reviewStatusFor(today, reviewDate),
          revision: entry.revision,
          version,
          transaction_id: txId,
          published_at_unix: liveList.at(-1)?.at ?? this.clock,
          files: [file],
        });
      }
    }
    return [...out.values()];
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
    const docId = field(doc.text, 'id');
    if (docId) {
      let count = 0;
      for (const d of this.docs.values()) if (field(d.text, 'id') === docId) count += 1;
      if (count > 1) throw new Error(`Duplicate document ID: ${docId}`);
    }
    doc.checkpoint = doc.text;
    doc.requested = true;
    doc.approved = false;
    const id = field(doc.text, 'id') ?? path;
    const list = (this.revisions_[id] ??= []);
    const h = hashOf(doc.text);
    const existing = list.find((r) => same(r.hash, h) && !this.returnedRevs.has(this.revKey(id, r.number)));
    if (existing) return existing.number;
    const rev = { id, number: list.length + 1, hash: h, summary: 'Sent for approval', source: doc.text };
    list.push(rev);
    return rev.number;
  }
  async approve(path: string, expected: number[], actor: string) {
    this.log(`approve:${actor}`);
    const doc = this.check(path, expected);
    const id = field(doc.text, 'id') ?? path;
    const rev = this.latestRevFor(doc, id);
    if (!doc.requested || doc.checkpoint !== doc.text || !rev || this.returnedRevs.has(this.revKey(id, rev.number))) {
      throw new Error('Review is stale or returned');
    }
    const key = this.revKey(id, rev.number);
    if (!this.candidates.has(key)) {
      await this.captureCandidate(path, rev.number, expected, actor);
    }
    const cand = this.candidates.get(key)!;
    this.approvals.set(key, {
      schema_version: 1,
      id,
      number: rev.number,
      source_hash: expected,
      candidate_hash: cand.digest,
      actor,
      approved_at_unix: (this.clock += 1),
    });
    doc.approved = true;
    return rev.number;
  }
  async returnToDraft(path: string, expected: number[], reason: string) {
    this.log(`return:${reason}`);
    const doc = this.check(path, expected);
    const id = field(doc.text, 'id') ?? path;
    const rev = this.latestRevFor(doc, id);
    if (rev) this.returnedRevs.add(this.revKey(id, rev.number));
    doc.approved = false;
    doc.requested = false;
  }
  private plan(path: string, expected: number[], options: PublishOptions): PublishPlan {
    const doc = this.check(path, expected);
    const id = field(doc.text, 'id') ?? path;
    const { list } = this.liveOf(id);
    if (this.stateOf(doc, id) !== 'approved') throw new Error('Only an approved snapshot can be published');
    const rev = this.latestRevFor(doc, id)?.number ?? 1;
    const explicit = !!options.profile;
    const name = options.profile ?? this.publishingProfile();
    const profile = this.plannedProfile(name, explicit, !!options.renderer);
    const formats = [profile.html && 'html', profile.pdf && 'pdf'].filter((f): f is string => !!f);
    return {
      id,
      revision: rev,
      version: list.length + 1,
      previous_version: list.at(-1)?.version ?? null,
      profile: name,
      formats,
      files: formats.map((f) => `${id}.${f}`),
      output_folder: this.open?.output ?? '',
      replaces_existing: list.length > 0,
      can_publish: !(profile.pdf && !options.renderer),
      pdf_unavailable_reason: this.pdfUnavailable(profile, explicit, !!options.renderer),
      html: `<!doctype html><html lang="en-AU"><body><h1>${field(doc.text, 'title')}</h1><p>Preview of what staff will see.</p></body></html>`,
    };
  }
  /** Mirrors core `publication_target` / `default_profile` (ADR-017). */
  private publishingProfile(): string {
    const current = this.currentPubIds[0] && this.publications.get(this.currentPubIds[0]);
    if (current) return current.journal.manifest.profile;
    const base = this.profiles.get('staff');
    const successor = this.profiles.get('staff-pdf');
    return base && !base.pdf && successor?.pdf && successor.html ? 'staff-pdf' : 'staff';
  }
  private profileHasHistory(name: string) {
    return [...this.publications.values()].some((p) => p.journal.manifest.profile.toLowerCase() === name.toLowerCase());
  }
  private plannedProfile(name: string, explicit: boolean, renderer: boolean): OutputProfile & { upgrade: boolean } {
    const existing = this.profiles.get(name);
    if (!existing) return { schema_version: 1, name, html: true, pdf: renderer, upgrade: false };
    if (!existing.pdf && existing.html && renderer && !explicit && !this.profileHasHistory(name)) return { ...existing, pdf: true, upgrade: true };
    return { ...existing, upgrade: false };
  }
  private pdfUnavailable(profile: OutputProfile, explicit: boolean, renderer: boolean): PublishPlan['pdf_unavailable_reason'] {
    if (profile.pdf) return renderer ? null : { kind: 'renderer_missing', message: 'This workspace publishes PDFs, but Typst 0.13.1 was not found on this computer. Choose the Typst location in Settings > Publishing, then publish again.' };
    if (!renderer) return { kind: 'renderer_missing', message: 'PDF output needs Typst 0.13.1, which was not found on this computer, so only the web page will be published. Choose the Typst location in Settings > Publishing to add PDFs.' };
    if (explicit) return { kind: 'other', message: `The selected output profile “${profile.name}” publishes web pages only.` };
    return { kind: 'workspace_html_only', message: 'This workspace was first published as web pages only, so PDFs are not created yet. Use Enable PDF publishing to add a PDF for every published document; the current web pages stay published.' };
  }
  typstReason = 'Typst 0.13.1 was not found. PolicyLoop looked in its own renderer folder, the POLICYLOOP_TYPST environment variable and C:\\Program Files\\PolicyLoop\\renderer\\typst.exe. Choose the Typst location to publish PDFs.';
  configuredTypst: string | null = null;
  async typstStatus(): Promise<TypstStatus> {
    this.log('typst_status');
    const path = this.configuredTypst ?? this.typstPath;
    return path
      ? { path, version: 'typst 0.13.1 (8ace67d9)', source: this.configuredTypst ? 'configured' : 'program_files', reason: null, configured: this.configuredTypst, rejected: [] }
      : { path: null, version: null, source: 'none', reason: this.typstReason, configured: null, rejected: [] };
  }
  async setTypstPath(path: string | null): Promise<TypstStatus> {
    this.log(`set_typst_path:${path ?? ''}`);
    if (path !== null && !/typst\.exe$/i.test(path)) throw new Error(`${path} is not Typst; choose the file named typst.exe.`);
    this.configuredTypst = path;
    return this.typstStatus();
  }
  async pdfPublishingStatus(): Promise<PdfPublishingStatus> {
    const name = this.publishingProfile();
    const profile = this.profiles.get(name);
    const current = this.currentPubIds[0] ? this.publications.get(this.currentPubIds[0]) : undefined;
    const next_step: EnablePdfChange = !profile ? 'created' : profile.pdf ? 'already_enabled' : current ? 'migrated' : this.profileHasHistory(name) ? 'forked' : 'upgraded';
    return {
      profile: name,
      formats: profile ? [profile.html && 'html', profile.pdf && 'pdf'].filter((f): f is string => !!f) : [],
      published_documents: new Set(current?.journal.manifest.entries.map((e) => e.id) ?? []).size,
      next_step,
    };
  }
  async enablePdfPublishing(): Promise<EnablePdfResult> {
    this.log('enable_pdf_publishing');
    const status = await this.typstStatus();
    if (!status.path) throw new Error(status.reason ?? 'Typst was not found');
    const { profile: name, next_step } = await this.pdfPublishingStatus();
    const done = (profile: string, change: EnablePdfChange, files: string[] = [], transaction_id: string | null = null) => ({ profile, change, transaction_id, files });
    if (next_step === 'already_enabled') return done(name, next_step);
    if (next_step === 'created' || next_step === 'upgraded') {
      this.profiles.set(name, { schema_version: 1, name, html: true, pdf: true });
      return done(name, next_step);
    }
    const successor = `${name}-pdf`;
    this.profiles.set(successor, { schema_version: 1, name: successor, html: true, pdf: true });
    if (next_step === 'forked') return done(successor, next_step);
    const prevId = this.currentPubIds[0];
    const prev = this.publications.get(prevId)!;
    const entries: PublicationEntry[] = [];
    const staged = new Map<string, number[]>();
    for (const e of prev.journal.manifest.entries) {
      entries.push(e);
      staged.set(e.output_name, this.staffFiles.get(e.output_name) ?? []);
      const text = this.versionsById.get(e.id)?.at(-1)?.text ?? '';
      const pdf = this.renderFakePdf(text, prev.theme);
      const output_name = e.output_name.replace(/\.html$/, '.pdf');
      entries.push({ ...e, output_name, output_hash: hashBytes(pdf) });
      this.staffFiles.set(output_name, pdf);
      staged.set(output_name, pdf);
    }
    const txId = `tx-enable-pdf-${this.publications.size + 1}`;
    this.publications.set(txId, {
      ...prev,
      journal: { schema_version: 1, transaction_id: txId, manifest: { schema_version: 1, profile: successor, entries }, stage: 'committed' },
      staged,
      previous: prevId,
      kind: 'lifecycle',
    });
    this.currentPubIds = [txId];
    return done(successor, 'migrated', entries.map((e) => e.output_name), txId);
  }
  async publishPlan(path: string, expected: number[], options: PublishOptions) {
    this.log('plan');
    return this.plan(path, expected, options);
  }
  async publish(path: string, expected: number[], options: PublishOptions): Promise<PublishResult> {
    this.log('publish');
    const plan = this.plan(path, expected, options);
    const text = this.doc(path).text;
    const at = (this.clock += 60);
    this.pushVersion({ id: plan.id, text, version: plan.version, at });
    const theme = options.theme ?? 'default';
    if (!this.themes.has(theme)) {
      this.themes.set(theme, `schema_version: 1\ntokens:\n  brand: ${JSON.stringify(options.brand ?? this.open?.name ?? 'PolicyLoop')}\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18\n`);
    }
    if (!plan.can_publish) throw new Error(plan.pdf_unavailable_reason?.message ?? 'PDF publishing needs Typst 0.13.1');
    const planned = this.plannedProfile(plan.profile, !!options.profile, !!options.renderer);
    if (!this.profiles.has(plan.profile) || planned.upgrade) {
      this.profiles.set(plan.profile, { schema_version: 1, name: plan.profile, html: planned.html, pdf: planned.pdf });
    }
    const prevId = this.currentPubIds[0];
    const prevEntries = prevId ? [...(this.publications.get(prevId)?.journal.manifest.entries ?? [])].filter((e) => e.id !== plan.id) : [];
    const newEntries: PublicationEntry[] = [];
    const staged = new Map<string, number[]>();
    for (const e of prevEntries) {
      newEntries.push(e);
      staged.set(e.output_name, this.staffFiles.get(e.output_name) ?? []);
    }
    for (const f of plan.files) {
      const bytes = f.endsWith('.pdf') ? this.renderFakePdf(text, theme) : this.renderFakeHtml(text, theme);
      newEntries.push({ id: plan.id, revision: plan.revision, source_hash: hashOf(text), output_name: f, output_hash: hashBytes(bytes) });
      this.staffFiles.set(f, bytes);
      staged.set(f, bytes);
    }
    const txId = `tx-${plan.id}-${plan.version}`;
    this.publications.set(txId, {
      journal: { schema_version: 1, transaction_id: txId, manifest: { schema_version: 1, profile: plan.profile, entries: newEntries }, stage: 'committed' },
      theme,
      staged,
      sealed: true,
      archived: true,
      ready: true,
      committed: true,
      aborted: false,
      previous: prevId,
      kind: prevId ? 'lifecycle' : 'new',
    });
    this.currentPubIds = [txId];
    return {
      transaction_id: txId,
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
    return this.configuredTypst ?? this.typstPath;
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
  draftPdfPreviews = new Map<string, number[]>();
  async draftPdf(path: string, theme: string, executable: string): Promise<number[]> {
    this.log(`draft_pdf:${path}:${theme}`);
    if (!executable.trim()) throw new Error('Trusted Typst executable required');
    this.doc(path);
    return Array.from(new TextEncoder().encode(`%PDF-1.7\n% ${path} (${theme})\n%%EOF\n`));
  }
  async saveDraftPdf(path: string, bytes: number[]): Promise<string> {
    this.log(`save_draft_pdf:${path}`);
    if (!this.open) throw new Error('No workspace is open');
    const stem =
      path
        .replace(/^.*[\\/]/, '')
        .replace(/\.md$/i, '')
        .replace(/[^a-z0-9_-]+/gi, '-')
        .replace(/^-+|-+$/g, '')
        .toLowerCase() || 'draft';
    const previewPath = `C:\\Users\\Local\\AppData\\Local\\Temp\\policyloop-draft-previews\\${stem}-draft-preview.pdf`;
    this.draftPdfPreviews.set(previewPath, [...bytes]);
    return previewPath;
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
  async publishedReviews(today: string): Promise<PublishedReviewEntry[]> {
    const seen = new Set<string>();
    const entries: PublishedReviewEntry[] = [];
    for (const txId of this.currentPubIds) {
      const pub = this.publications.get(txId);
      if (!pub || !pub.committed) continue;
      for (const item of pub.journal.manifest.entries) {
        const key = this.revKey(item.id, item.revision);
        if (seen.has(key)) continue;
        seen.add(key);
        const [cand] = await this.approvedSnapshot(item.id, item.revision);
        const title = field(cand.source, 'title') ?? item.id;
        const reviewDate = field(cand.source, 'review_date');
        entries.push({
          transaction_id: txId,
          document_id: item.id,
          revision: item.revision,
          title,
          review_date: reviewDate,
          status: reviewStatusFor(today, reviewDate),
        });
      }
    }
    entries.sort((a, b) => a.document_id.localeCompare(b.document_id) || a.revision - b.revision);
    return entries;
  }
  async publishedReminders(today: string): Promise<PublishedReviewEntry[]> {
    const all = await this.publishedReviews(today);
    return all
      .filter((e) => e.status === 'overdue' || e.status === 'due_today')
      .sort((a, b) => (a.review_date ?? '').localeCompare(b.review_date ?? '') || a.document_id.localeCompare(b.document_id));
  }

  // Candidate approval governance
  async captureCandidate(path: string, number: number, expected: number[], actor: string): Promise<number[]> {
    this.log(`capture_candidate:${path}:${number}`);
    if (!actor.trim() || actor.length > 240 || /[\u0000-\u001f]/.test(actor)) throw new Error('Invalid approver');
    const doc = this.check(path, expected);
    const id = field(doc.text, 'id');
    if (!id) throw new Error('Missing ID');
    const rev = (this.revisions_[id] ?? []).find((r) => r.number === number);
    if (!rev || !doc.requested || !same(rev.hash, expected) || this.returnedRevs.has(this.revKey(id, number))) {
      throw new Error('Review is stale or returned');
    }
    const key = this.revKey(id, number);
    if (this.candidates.has(key)) throw new Error('Candidate already captured');
    const deps = this.discoverDeps(path, doc.text);
    const digest = hashOf(`${id}:${number}:${hexOf(expected)}:${deps.map((d) => hexOf(d.hash)).join(',')}`);
    this.candidates.set(key, {
      schema_version: 1,
      id,
      number,
      source_path: `content/${path}`,
      source: doc.text,
      hash: [...expected],
      approver: actor,
      captured_at_unix: (this.clock += 1),
      dependencies: deps,
      digest,
    });
    return digest;
  }
  async candidateDigest(id: string, number: number): Promise<number[]> {
    const c = this.candidates.get(this.revKey(id, number));
    if (!c) throw new Error('Candidate not found');
    return [...c.digest];
  }
  async withdrawCandidate(id: string, number: number, actor: string, reason: string): Promise<CandidateWithdrawal> {
    this.log(`withdraw_candidate:${id}:${number}`);
    if (!actor.trim() || !reason.trim()) throw new Error('Actor and withdrawal reason required');
    const key = this.revKey(id, number);
    const c = this.candidates.get(key);
    if (!c) throw new Error('Candidate not found');
    if (this.withdrawals.has(key)) throw new Error('Withdrawal already recorded');
    const record: CandidateWithdrawal = {
      schema_version: 1,
      id,
      number,
      hash: [...c.hash],
      actor,
      reason,
      withdrawn_at_unix: (this.clock += 1),
    };
    this.withdrawals.set(key, record);
    return record;
  }
  async supersedeCandidate(id: string, number: number, successor: number, actor: string): Promise<CandidateSupersession> {
    this.log(`supersede_candidate:${id}:${number}:${successor}`);
    if (successor <= number || !actor.trim()) throw new Error('Invalid successor or actor');
    const oldKey = this.revKey(id, number);
    const newKey = this.revKey(id, successor);
    const oldC = this.candidates.get(oldKey);
    const newC = this.candidates.get(newKey);
    if (!oldC || !newC) throw new Error('Candidate not found');
    if (this.withdrawals.has(oldKey) || this.withdrawals.has(newKey) || this.returnedRevs.has(newKey)) {
      throw new Error('Inactive candidate');
    }
    if (this.supersessions.has(oldKey)) throw new Error('Supersession already recorded');
    const record: CandidateSupersession = {
      schema_version: 1,
      id,
      number,
      hash: [...oldC.hash],
      successor,
      successor_hash: [...newC.hash],
      actor,
      recorded_at_unix: (this.clock += 1),
    };
    this.supersessions.set(oldKey, record);
    return record;
  }
  async candidateWithdrawal(id: string, number: number): Promise<CandidateWithdrawal | null> {
    const key = this.revKey(id, number);
    if (!this.candidates.has(key)) throw new Error('Candidate not found');
    return this.withdrawals.get(key) ?? null;
  }
  async candidateSupersession(id: string, number: number): Promise<CandidateSupersession | null> {
    const key = this.revKey(id, number);
    if (!this.candidates.has(key)) throw new Error('Candidate not found');
    return this.supersessions.get(key) ?? null;
  }
  async approvedSnapshot(id: string, number: number): Promise<[ApprovalCandidate, FinalApproval]> {
    const key = this.revKey(id, number);
    const cand = this.candidates.get(key);
    if (!cand) throw new Error('Candidate not found');
    if (this.returnedRevs.has(key) || this.withdrawals.has(key) || this.supersessions.has(key)) {
      throw new Error('Inactive approval');
    }
    const approval = this.approvals.get(key);
    if (!approval) throw new Error('Invalid approval record');
    const { digest: _d, ...rest } = cand;
    return [rest, approval];
  }

  // Document move, rename and move recovery
  private hasRelativeRefs(text: string): boolean {
    if (/\{\{include:|\}\}|\]\[/.test(text)) return true;
    const matches = text.matchAll(/\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g);
    for (const m of matches) {
      const dest = m[1];
      if (!/^[a-z]+:/i.test(dest) && !dest.startsWith('#')) return true;
    }
    return false;
  }
  async movePreflight(from: string, to: string, expected: number[]): Promise<MovePreflight> {
    this.check(from, expected);
    const blockers: string[] = [];
    let target = to.trim();
    try {
      target = normalizeContentPath(to);
    } catch (e) {
      blockers.push(e instanceof Error ? e.message : String(e));
    }
    if (target === from) blockers.push('Source and destination paths must differ');
    if (this.docs.has(target)) blockers.push('Destination already exists');
    let scanned = 0;
    for (const [docPath, doc] of this.docs.entries()) {
      scanned += 1;
      if (this.hasRelativeRefs(doc.text)) {
        blockers.push(`${docPath}: references require explicit migration`);
      }
    }
    return { from, to: target, blockers, scanned };
  }
  async moveUnlinkedDocument(id: string, from: string, to: string, expected: number[]): Promise<Snapshot> {
    this.log(`move_unlinked:${from}->${to}`);
    if (!/^[a-z0-9-]{1,80}$/.test(id)) throw new Error('Invalid move ID');
    if (this.moveRecords.has(id)) throw new Error('Move record already exists');
    const doc = this.check(from, expected);
    const target = normalizeContentPath(to);
    this.moveRecords.set(id, { record: { from, to: target, hash: [...expected] }, status: 'Conflict' });
    const report = await this.movePreflight(from, target, expected);
    if (report.blockers.length > 0) throw new Error(`Move blocked: ${report.blockers.join('; ')}`);
    this.docs.set(target, { ...doc });
    this.docs.delete(from);
    this.moveRecords.set(id, { record: { from, to: target, hash: [...expected] }, status: 'DestinationOnly' });
    return { text: doc.text, hash: hashOf(doc.text) };
  }
  async resumeRenameDocument(from: string, to: string, expected: number[]): Promise<Snapshot> {
    this.log(`resume_rename:${from}->${to}`);
    const target = normalizeContentPath(to);
    if (parentDir(from) !== parentDir(target) || from === target) throw new Error('Interrupted rename must share a directory');
    const src = this.check(from, expected);
    const dst = this.check(target, expected);
    if (src.text !== dst.text) throw new Error('Destination bytes do not match');
    this.docs.delete(from);
    for (const entry of this.moveRecords.values()) {
      if (entry.record.from === from && entry.record.to === target) entry.status = 'DestinationOnly';
    }
    return { text: dst.text, hash: hashOf(dst.text) };
  }
  async linkedMovePreview(from: string, to: string, expected: number[]): Promise<[LinkedMovePlan, string]> {
    this.check(from, expected);
    const blockers: string[] = [];
    let target = to.trim();
    try {
      target = normalizeContentPath(to);
    } catch (e) {
      blockers.push(e instanceof Error ? e.message : String(e));
    }
    if (target === from) blockers.push('Source and destination paths must differ');
    if (this.docs.has(target)) blockers.push('Destination already exists');
    const rewrites: ReferenceRewrite[] = [];
    const oldTargetWorkspace = `content/${from}`;
    const newTargetWorkspace = `content/${target}`;
    for (const [docPath, doc] of this.docs.entries()) {
      if (/\{\{include:|\]\[/.test(doc.text)) {
        const refMatch = /\{\{include:([^}\s]+)\}\}/.exec(doc.text);
        if (refMatch && (refMatch[1] === `content/${from}` || refMatch[1] === from)) {
          blockers.push(`${docPath}: include reference requires manual review`);
          continue;
        }
      }
      let nextText = doc.text;
      let changed = false;
      nextText = nextText.replace(/(!?\[[^\]]*\]\()([^)\s]+)((?:\s+"[^"]*")?\))/g, (full, pre, dest, post) => {
        const resolved = resolveRelativeFromDoc(docPath, dest);
        if (!resolved) return full;
        if (docPath !== from && resolved === oldTargetWorkspace) {
          changed = true;
          return `${pre}${relativeFromTo(docPath, newTargetWorkspace)}${post}`;
        }
        if (docPath === from && parentDir(from) !== parentDir(target)) {
          changed = true;
          return `${pre}${relativeFromTo(target, resolved)}${post}`;
        }
        return full;
      });
      if (changed) {
        rewrites.push({ document: docPath, expected: hashOf(doc.text), original: doc.text, proposed: nextText });
      }
    }
    const plan: LinkedMovePlan = { from, to: target, rewrites, blockers };
    const digest = hexOf(hashOf(JSON.stringify(plan)));
    return [plan, digest];
  }
  async reserveLinkedMove(id: string, from: string, to: string, expected: number[], previewDigest: string): Promise<void> {
    this.log(`reserve_linked_move:${id}`);
    if (!/^[a-z0-9-]{1,80}$/.test(id)) throw new Error('Invalid move ID');
    if (this.linkedMigrations.has(id)) throw new Error('Migration already reserved');
    const [plan, digest] = await this.linkedMovePreview(from, to, expected);
    if (digest !== previewDigest) throw new Error('Move preview changed since review');
    if (plan.blockers.length > 0) throw new Error(`Move blocked: ${plan.blockers.join('; ')}`);
    const states: [string, LinkedMoveArtifactState][] = [
      [from, 'Original'],
      [plan.to, 'Absent'],
      ...plan.rewrites.filter((r) => r.document !== from).map((r): [string, LinkedMoveArtifactState] => [r.document, 'Original']),
    ];
    this.linkedMigrations.set(id, { from, to: plan.to, expected: [...expected], plan, digest, states, progress: [] });
  }
  async executeLinkedMove(id: string): Promise<Snapshot> {
    this.log(`execute_linked_move:${id}`);
    const mig = this.linkedMigrations.get(id);
    if (!mig) throw new Error('Migration not found');
    const doc = this.check(mig.from, mig.expected);
    if (this.docs.has(mig.to)) throw new Error('Destination already exists');
    for (const rw of mig.plan.rewrites) this.check(rw.document, rw.expected);
    const selfRewrite = mig.plan.rewrites.find((r) => r.document === mig.from);
    const movedText = selfRewrite ? selfRewrite.proposed : doc.text;
    this.docs.set(mig.to, { ...doc, text: movedText, edited: (this.clock += 60) });
    mig.progress = ['destination-created'];
    for (const rw of mig.plan.rewrites) {
      if (rw.document === mig.from) continue;
      const other = this.doc(rw.document);
      other.text = rw.proposed;
      other.edited = this.clock += 60;
    }
    this.docs.delete(mig.from);
    mig.progress = ['destination-created', 'references-applied', 'forward-complete'];
    mig.states = [
      [mig.from, 'Absent'],
      [mig.to, 'Migrated'],
      ...mig.plan.rewrites.filter((r) => r.document !== mig.from).map((r): [string, LinkedMoveArtifactState] => [r.document, 'Migrated']),
    ];
    return { text: movedText, hash: hashOf(movedText) };
  }
  async listMoveRecords(): Promise<[string, MoveRecord, MoveRecordStatus][]> {
    return [...this.moveRecords.entries()].map(([id, v]) => [id, v.record, v.status]);
  }
  async retryMove(id: string): Promise<Snapshot> {
    this.log(`retry_move:${id}`);
    const entry = this.moveRecords.get(id);
    if (!entry) throw new Error('Move record not found');
    if (entry.status !== 'SourceOnly') throw new Error('Retry requires SourceOnly status');
    const doc = this.check(entry.record.from, entry.record.hash);
    if (this.docs.has(entry.record.to)) throw new Error('Destination already exists');
    this.docs.set(entry.record.to, { ...doc });
    this.docs.delete(entry.record.from);
    entry.status = 'DestinationOnly';
    return { text: doc.text, hash: hashOf(doc.text) };
  }
  async listLinkedMigrations(): Promise<string[]> {
    return [...this.linkedMigrations.keys()].sort();
  }
  async inspectLinkedMove(id: string): Promise<[string, LinkedMoveArtifactState][]> {
    const mig = this.linkedMigrations.get(id);
    if (!mig) throw new Error('Migration not found');
    return mig.states;
  }
  async migrationProgress(id: string): Promise<string[]> {
    const mig = this.linkedMigrations.get(id);
    if (!mig) throw new Error('Migration not found');
    return [...mig.progress];
  }
  async resumeLinkedMove(id: string): Promise<void> {
    this.log(`resume_linked_move:${id}`);
    await this.executeLinkedMove(id);
  }
  async rollbackLinkedMove(id: string): Promise<void> {
    this.log(`rollback_linked_move:${id}`);
    const mig = this.linkedMigrations.get(id);
    if (!mig) throw new Error('Migration not found');
    for (const rw of mig.plan.rewrites) {
      if (rw.document === mig.from) continue;
      const other = this.docs.get(rw.document);
      if (other) other.text = rw.original;
    }
    if (!this.docs.has(mig.from)) {
      const moved = this.docs.get(mig.to);
      if (moved) {
        const selfRw = mig.plan.rewrites.find((r) => r.document === mig.from);
        this.docs.set(mig.from, { ...moved, text: selfRw ? selfRw.original : moved.text });
      }
    }
    mig.progress = [...mig.progress, 'originals-restored'];
    mig.states = mig.states.map(([p]) => [p, p === mig.to ? 'Migrated' : 'Original']);
  }
  async acknowledgeMigration(id: string): Promise<void> {
    this.log(`acknowledge_migration:${id}`);
    const mig = this.linkedMigrations.get(id);
    if (!mig) throw new Error('Migration not found');
    if (!mig.progress.includes('reconciled')) mig.progress.push('reconciled');
  }

  // Raster assets
  async importDocumentAsset(path: string, bytes: number[]): Promise<string> {
    this.log(`import_asset:${path}`);
    this.doc(path);
    if (bytes.length === 0 || bytes.length > 16 * 1024 * 1024) throw new Error('Asset size out of bounds');
    let ext: 'png' | 'jpg' | 'gif' | null = null;
    if (bytes.length >= 8 && bytes[0] === 0x89 && bytes[1] === 0x50 && bytes[2] === 0x4e && bytes[3] === 0x47 && bytes[4] === 0x0d && bytes[5] === 0x0a && bytes[6] === 0x1a && bytes[7] === 0x0a) {
      ext = 'png';
    } else if (bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) {
      ext = 'jpg';
    } else if (bytes.length >= 6 && String.fromCharCode(...bytes.slice(0, 6)).match(/^GIF8[79]a$/)) {
      ext = 'gif';
    }
    if (!ext) throw new Error('Unsupported raster asset format (expected PNG, JPEG or GIF)');
    const digest = hexOf(hashBytes(bytes));
    const filename = `${digest}.${ext}`;
    this.assets.set(`assets/${filename}`, [...bytes]);
    const depth = path.split('/').length;
    return `${'../'.repeat(depth)}assets/${filename}`;
  }

  // Register
  async documentRegister(): Promise<string> {
    this.log('document_register');
    const idCounts = new Map<string, number>();
    for (const d of this.docs.values()) {
      const id = field(d.text, 'id');
      if (id) idCounts.set(id, (idCounts.get(id) ?? 0) + 1);
    }
    let out = 'ID,Title,Path,Duplicate ID\r\n';
    for (const p of [...this.docs.keys()].sort()) {
      const d = this.docs.get(p)!;
      const id = field(d.text, 'id') ?? '';
      const title = field(d.text, 'title') ?? p;
      const dup = id ? (idCounts.get(id) ?? 0) > 1 : false;
      out += `${csvCell(id)},${csvCell(title)},${csvCell(p)},${dup}\r\n`;
    }
    return out;
  }

  // Batch & theme-only rebuild publishing
  async listProfiles(): Promise<OutputProfile[]> {
    return [...this.profiles.values()].sort((a, b) => a.name.localeCompare(b.name));
  }
  async createProfile(profile: OutputProfile): Promise<void> {
    this.log(`create_profile:${profile.name}`);
    if (profile.schema_version !== 1 || !validId(profile.name.toLowerCase()) || (!profile.html && !profile.pdf)) {
      throw new Error('Invalid output profile');
    }
    if ([...this.profiles.keys()].some((k) => k.toLowerCase() === profile.name.toLowerCase())) {
      throw new Error('Profile already exists');
    }
    this.profiles.set(profile.name, { ...profile });
  }
  private impactForPublication(txId: string): PublicationImpactReport {
    const pub = this.publications.get(txId);
    if (!pub) return { transaction_id: txId, artifacts: [], error: 'Publication not found' };
    const artifacts: ApprovedDependencyImpact[] = pub.journal.manifest.entries.map((entry) => {
      const key = this.revKey(entry.id, entry.revision);
      const cand = this.candidates.get(key);
      if (!cand || !this.isApprovalActive(entry.id, entry.revision)) {
        return { document_id: entry.id, revision: entry.revision, output_name: entry.output_name, changes: [], requires_review: true, error: 'Inactive approval' };
      }
      if (!same(cand.hash, entry.source_hash)) {
        return { document_id: entry.id, revision: entry.revision, output_name: entry.output_name, changes: [], requires_review: true, error: 'Approved source mismatch' };
      }
      const changes: DependencyChange[] = [];
      for (const pin of cand.dependencies) {
        const curBytes = pin.path.startsWith('assets/')
          ? this.assets.get(pin.path)
          : (() => {
              const d = this.docs.get(pin.path.replace(/^content\//, ''));
              return d ? Array.from(new TextEncoder().encode(d.text)) : undefined;
            })();
        if (!curBytes) changes.push({ path: pin.path, kind: 'removed' });
        else if (!same(hashBytes(curBytes), pin.hash)) changes.push({ path: pin.path, kind: 'modified' });
      }
      return { document_id: entry.id, revision: entry.revision, output_name: entry.output_name, changes, requires_review: changes.length > 0, error: null };
    });
    return { transaction_id: txId, artifacts, error: null };
  }
  async currentImpact(): Promise<PublicationImpactReport[]> {
    return this.currentPubIds.map((txId) => this.impactForPublication(txId));
  }
  async publicationPrepare(id: string, profileName: string, theme: string, selection: PublicationSelection[], renderer: string | null): Promise<PublicationJournal> {
    this.log(`publication_prepare:${id}`);
    if (!/^[a-z0-9_-]{1,120}$/.test(id) || selection.length === 0) throw new Error('Invalid publication selection');
    if (this.publications.has(id)) throw new Error('Publication transaction already exists');
    const profile = [...this.profiles.values()].find((p) => p.name.toLowerCase() === profileName.toLowerCase());
    if (!profile) throw new Error('Output profile not found');
    if (!this.themes.has(theme)) throw new Error('Missing theme');
    if (profile.pdf && !renderer?.trim()) throw new Error('Trusted renderer required');
    const seen = new Set<string>();
    const entries: PublicationEntry[] = [];
    for (const item of selection) {
      if (seen.has(item.id)) throw new Error('Duplicate selected document');
      seen.add(item.id);
      const [cand] = await this.approvedSnapshot(item.id, item.revision);
      if (profile.html) {
        const bytes = this.renderFakeHtml(cand.source, theme);
        entries.push({ id: item.id, revision: item.revision, source_hash: [...cand.hash], output_name: `${item.id}.html`, output_hash: hashBytes(bytes) });
      }
      if (profile.pdf) {
        const bytes = this.renderFakePdf(cand.source, theme);
        entries.push({ id: item.id, revision: item.revision, source_hash: [...cand.hash], output_name: `${item.id}.pdf`, output_hash: hashBytes(bytes) });
      }
    }
    const journal: PublicationJournal = { schema_version: 1, transaction_id: id, manifest: { schema_version: 1, profile: profile.name, entries }, stage: 'prepared' };
    this.publications.set(id, { journal, theme, staged: new Map(), sealed: false, archived: false, ready: false, committed: false, aborted: false });
    return journal;
  }
  async publicationRebuild(previous: string, id: string, theme: string, renderer: string | null): Promise<void> {
    this.log(`publication_rebuild:${previous}->${id}`);
    if (!this.currentPubIds.includes(previous)) throw new Error('Publication is not current');
    const impact = this.impactForPublication(previous);
    if (impact.error || impact.artifacts.some((a) => a.requires_review)) {
      throw new Error('Dependency change or unresolved approval requires review');
    }
    if (!this.themes.has(theme)) throw new Error('Missing theme');
    if (this.publications.has(id)) throw new Error('Publication transaction already exists');
    const prev = this.publications.get(previous)!;
    const entries: PublicationEntry[] = [];
    for (const old of prev.journal.manifest.entries) {
      const [cand] = await this.approvedSnapshot(old.id, old.revision);
      const isPdf = old.output_name.endsWith('.pdf');
      if (isPdf && !renderer?.trim()) throw new Error('Trusted renderer required');
      const bytes = isPdf ? this.renderFakePdf(cand.source, theme) : this.renderFakeHtml(cand.source, theme);
      entries.push({ ...old, output_hash: hashBytes(bytes) });
    }
    const journal: PublicationJournal = {
      schema_version: 1,
      transaction_id: id,
      manifest: { schema_version: 1, profile: prev.journal.manifest.profile, entries },
      stage: 'prepared',
    };
    this.publications.set(id, { journal, theme, staged: new Map(), sealed: false, archived: false, ready: false, committed: false, aborted: false });
  }
  async publicationPlan(id: string): Promise<PublicationJournal> {
    const pub = this.publications.get(id);
    if (!pub) throw new Error('Publication plan not found');
    return pub.journal;
  }
  async publicationStageHtml(id: string, name: string, theme: string): Promise<void> {
    const pub = this.publications.get(id);
    if (!pub || pub.aborted || pub.committed) throw new Error('Publication not open');
    const entry = pub.journal.manifest.entries.find((e) => e.output_name === name);
    if (!entry) throw new Error('Artifact not in manifest');
    const [cand] = await this.approvedSnapshot(entry.id, entry.revision);
    const bytes = this.renderFakeHtml(cand.source, theme);
    if (!same(hashBytes(bytes), entry.output_hash)) throw new Error('Artifact size or hash mismatch');
    pub.staged.set(name, bytes);
  }
  async publicationStagePdf(id: string, name: string, theme: string, renderer: string): Promise<void> {
    if (!renderer.trim()) throw new Error('Trusted renderer required');
    const pub = this.publications.get(id);
    if (!pub || pub.aborted || pub.committed) throw new Error('Publication not open');
    const entry = pub.journal.manifest.entries.find((e) => e.output_name === name);
    if (!entry) throw new Error('Artifact not in manifest');
    const [cand] = await this.approvedSnapshot(entry.id, entry.revision);
    const bytes = this.renderFakePdf(cand.source, theme);
    if (!same(hashBytes(bytes), entry.output_hash)) throw new Error('Artifact size or hash mismatch');
    pub.staged.set(name, bytes);
  }
  async publicationSeal(id: string): Promise<void> {
    const pub = this.publications.get(id);
    if (!pub || pub.staged.size !== pub.journal.manifest.entries.length) throw new Error('Incomplete stage');
    pub.sealed = true;
    pub.journal.stage = 'staged';
  }
  async publicationArchive(id: string): Promise<void> {
    const pub = this.publications.get(id);
    if (!pub || !pub.sealed) throw new Error('Stage not sealed');
    pub.archived = true;
  }
  async publicationReady(id: string, renderer: string | null): Promise<void> {
    const pub = this.publications.get(id);
    if (!pub || !pub.archived) throw new Error('Stage not archived');
    if (pub.journal.manifest.entries.some((e) => e.output_name.endsWith('.pdf')) && !renderer?.trim()) throw new Error('Trusted renderer required');
    pub.ready = true;
  }
  private finaliseCommittedPublication(pub: StoredPublication, previous?: string, allowRemoval = false) {
    if (previous) {
      const prevPub = this.publications.get(previous);
      if (prevPub && allowRemoval) {
        const nextNames = new Set(pub.journal.manifest.entries.map((e) => e.output_name));
        for (const old of prevPub.journal.manifest.entries) {
          if (!nextNames.has(old.output_name)) this.staffFiles.delete(old.output_name);
        }
      }
      this.currentPubIds = this.currentPubIds.filter((x) => x !== previous);
    }
    for (const entry of pub.journal.manifest.entries) {
      const bytes = pub.staged.get(entry.output_name)!;
      this.staffFiles.set(entry.output_name, [...bytes]);
      const cand = this.candidates.get(this.revKey(entry.id, entry.revision));
      if (cand) {
        const existing = this.versionsById.get(entry.id) ?? [];
        if (existing.at(-1)?.text !== cand.source) {
          this.pushVersion({ id: entry.id, text: cand.source, version: existing.length + 1, at: (this.clock += 1) });
        }
      }
    }
    pub.committed = true;
    pub.journal.stage = 'committed';
    this.currentPubIds = [...this.currentPubIds, pub.journal.transaction_id];
  }
  async publicationCommit(id: string, _renderer: string | null): Promise<void> {
    this.log(`publication_commit:${id}`);
    const pub = this.publications.get(id);
    if (!pub || !pub.ready || pub.aborted || pub.committed) throw new Error('Publication not ready');
    for (const e of pub.journal.manifest.entries) {
      if (this.staffFiles.has(e.output_name)) throw new Error('Existing staff output; replacement not supported');
    }
    this.finaliseCommittedPublication(pub);
  }
  async publicationAbort(id: string): Promise<void> {
    const pub = this.publications.get(id);
    if (!pub || pub.committed) throw new Error('Publication already closed');
    pub.aborted = true;
    pub.journal.stage = 'aborted';
  }
  async publicationManifestChanges(previous: string, id: string): Promise<ManifestChange[]> {
    const prev = this.publications.get(previous);
    const next = this.publications.get(id);
    if (!prev || !next) throw new Error('Publication not found');
    const out: ManifestChange[] = [];
    for (const old of prev.journal.manifest.entries) {
      const match = next.journal.manifest.entries.find((e) => e.output_name.toLowerCase() === old.output_name.toLowerCase());
      const kind = !match
        ? 'removed'
        : match.id !== old.id || match.output_name !== old.output_name
          ? 'identity_conflict'
          : match.revision < old.revision
            ? 'downgrade'
            : same(match.output_hash, old.output_hash) && match.revision === old.revision
              ? 'unchanged'
              : 'changed';
      out.push({ output_name: old.output_name, kind, previous_hash: old.output_hash, next_hash: match?.output_hash ?? null });
    }
    for (const e of next.journal.manifest.entries) {
      if (!prev.journal.manifest.entries.some((p) => p.output_name.toLowerCase() === e.output_name.toLowerCase())) {
        out.push({ output_name: e.output_name, kind: 'added', previous_hash: null, next_hash: e.output_hash });
      }
    }
    return out.sort((a, b) => a.output_name.localeCompare(b.output_name));
  }
  async lifecycleReserve(previous: string, id: string, allowRemoval: boolean, renderer: string | null): Promise<void> {
    this.log(`lifecycle_reserve:${previous}->${id}`);
    if (!this.currentPubIds.includes(previous)) throw new Error('Publication is not current');
    const pub = this.publications.get(id);
    if (!pub || !pub.ready) throw new Error('Publication not ready');
    if (pub.journal.manifest.entries.some((e) => e.output_name.endsWith('.pdf')) && !renderer?.trim()) throw new Error('Trusted renderer required');
    const prev = this.publications.get(previous)!;
    for (const e of prev.journal.manifest.entries) {
      const disk = this.staffFiles.get(e.output_name);
      if (!disk || !same(hashBytes(disk), e.output_hash)) throw new Error('Previous staff generation changed');
    }
    const changes = await this.publicationManifestChanges(previous, id);
    if (changes.some((c) => c.kind === 'identity_conflict' || c.kind === 'downgrade')) throw new Error('Invalid lifecycle change');
    if (!allowRemoval && changes.some((c) => c.kind === 'removed')) throw new Error('Removal requires explicit authorisation');
    pub.previous = previous;
    pub.kind = 'lifecycle';
    pub.allowRemoval = allowRemoval;
  }
  async lifecycleApply(id: string, rollback: boolean, allowRemoval: boolean, _renderer: string | null): Promise<void> {
    this.log(`lifecycle_apply:${id}:${rollback}`);
    const pub = this.publications.get(id);
    if (!pub || pub.kind !== 'lifecycle' || !pub.previous || pub.aborted || pub.committed) throw new Error('Lifecycle not reserved');
    if (rollback) {
      pub.aborted = true;
      return;
    }
    if (!pub.allowRemoval && allowRemoval) throw new Error('Lifecycle conflict or removal not authorised');
    this.finaliseCommittedPublication(pub, pub.previous, allowRemoval && Boolean(pub.allowRemoval));
  }
  async publicationReplacementCheck(previous: string, id: string, renderer: string | null): Promise<void> {
    const prev = this.publications.get(previous);
    const next = this.publications.get(id);
    if (!prev || !next || !this.currentPubIds.includes(previous)) throw new Error('Publication not current');
    if (next.journal.manifest.entries.some((e) => e.output_name.endsWith('.pdf')) && !renderer?.trim()) throw new Error('Trusted renderer required');
    for (const e of prev.journal.manifest.entries) {
      const disk = this.staffFiles.get(e.output_name);
      if (!disk) throw new Error('Missing or conflicting staff file; manual recovery required');
      if (!same(hashBytes(disk), e.output_hash)) throw new Error('Missing or conflicting staff file; manual recovery required');
    }
  }
  async publicationReplacementReserve(previous: string, id: string, renderer: string | null): Promise<void> {
    await this.publicationReplacementCheck(previous, id, renderer);
    const pub = this.publications.get(id)!;
    pub.previous = previous;
    pub.kind = 'replacement';
  }
  async publicationReplacementExecute(id: string, renderer: string | null): Promise<void> {
    this.log(`publication_replacement_execute:${id}`);
    const pub = this.publications.get(id);
    if (!pub || pub.kind !== 'replacement' || !pub.previous || pub.committed || pub.aborted) throw new Error('Invalid replacement reservation');
    await this.publicationReplacementCheck(pub.previous, id, renderer);
    this.finaliseCommittedPublication(pub, pub.previous, false);
  }
  async publicationRestoreMissing(id: string, name: string, renderer: string | null): Promise<void> {
    this.log(`publication_restore_missing:${id}:${name}`);
    if (!this.currentPubIds.includes(id)) throw new Error('Publication is not current');
    const pub = this.publications.get(id)!;
    const entry = pub.journal.manifest.entries.find((e) => e.output_name === name);
    if (!entry) throw new Error('Artifact not in committed manifest');
    if (name.endsWith('.pdf') && !renderer?.trim()) throw new Error('Trusted renderer required');
    await this.approvedSnapshot(entry.id, entry.revision);
    if (this.staffFiles.has(name)) throw new Error('Staff artifact already exists');
    const archived = pub.staged.get(name);
    if (!archived) throw new Error('Archive artifact missing');
    this.staffFiles.set(name, [...archived]);
  }

  // Reference lookup and metadata diagnostics
  async resolveDocumentReference(id: string): Promise<DocumentReference> {
    this.log(`resolve_reference:${id}`);
    const trimmed = id.trim();
    if (!trimmed) throw new Error('Document reference not found');
    const matches: DocumentReference[] = [];
    for (const [p, d] of this.docs.entries()) {
      if (field(d.text, 'id') === trimmed) {
        matches.push({ id: trimmed, path: p, title: field(d.text, 'title') ?? p });
      }
    }
    if (matches.length === 0) throw new Error(`Document reference not found: ${trimmed}`);
    if (matches.length > 1) throw new Error(`Ambiguous document reference: ${trimmed}`);
    return matches[0];
  }
  async metadataDiagnostics(path: string): Promise<MetadataDiagnostic[]> {
    this.log(`metadata_diagnostics:${path}`);
    const doc = this.doc(path);
    const out: MetadataDiagnostic[] = [];
    const id = field(doc.text, 'id');
    const title = field(doc.text, 'title');
    const collection = field(doc.text, 'collection');
    if (!id?.trim()) out.push({ field: 'id', code: 'missing_required', message: 'Missing required field: id' });
    if (!title?.trim()) out.push({ field: 'title', code: 'missing_required', message: 'Missing required field: title' });
    if (!collection?.trim()) {
      out.push({ field: 'collection', code: 'missing_required', message: 'Missing required field: collection' });
    } else {
      const col = this.collections_.find((c) => c.id === collection);
      if (!col) {
        out.push({ field: 'collection', code: 'unknown_collection', message: `Unknown collection: ${collection}` });
      } else {
        for (const req of col.schema.required_metadata) {
          if (!field(doc.text, req)?.trim()) {
            out.push({ field: req, code: 'missing_required', message: `Missing required field for ${col.schema.name}: ${req}` });
          }
        }
      }
    }
    if (id?.trim()) {
      let count = 0;
      for (const d of this.docs.values()) if (field(d.text, 'id') === id.trim()) count += 1;
      if (count > 1) out.push({ field: 'id', code: 'duplicate_id', message: `Duplicate document ID: ${id}` });
    }
    return out;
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
