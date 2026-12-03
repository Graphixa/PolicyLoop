// In-memory stand-in for the Rust core. It follows the same derived-state and version rules
// (docs/DECISIONS.md ADR-015) so UI tests and browser previews behave like the desktop app.
// All sample content is synthetic.
import type { Api } from './api';
import type {
  Change,
  CollectionEntry,
  DocState,
  DocumentSummary,
  PublishedDocument,
  PublishOptions,
  PublishPlan,
  PublishResult,
  RecentWorkspace,
  InterruptedPublication,
  RecoveryReport,
  ReviewStatus,
  Revision,
  Snapshot,
  WorkspaceStatus,
} from './types';
import { daysUntil } from './labels';

type Doc = { text: string; edited: number; checkpoint: string | null; requested: boolean; approved: boolean };
type Version = { id: string; text: string; version: number; at: number };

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

export class FakeBackend implements Api {
  docs = new Map<string, Doc>();
  versions: Version[] = [];
  revisions_: Record<string, Revision[]> = {};
  collections_: CollectionEntry[] = [{ id: 'clinical', schema: { name: 'Clinical care', required_metadata: [], review_interval_months: 12 } }];
  recent: RecentWorkspace[] = [];
  open: WorkspaceStatus | null = null;
  calls: string[] = [];
  clock = 1_765_000_000;
  externalWrites = 0;
  today: string;

  constructor(options: FakeOptions = {}) {
    this.today = options.today ?? '2026-12-02';
  }

  seed(path: string, text: string, state: DocState = 'draft') {
    this.docs.set(path, { text, edited: (this.clock += 60), checkpoint: null, requested: false, approved: false });
    const id = field(text, 'id') ?? path;
    if (state !== 'draft') {
      const doc = this.docs.get(path)!;
      doc.checkpoint = text;
      doc.requested = true;
      if (state === 'approved' || state === 'published') doc.approved = true;
      if (state === 'published') this.versions.push({ id, text, version: this.versions.filter((v) => v.id === id).length + 1, at: this.clock });
    }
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
    const list = this.versions.filter((v) => v.id === id);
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
    return [...latest.values()].map((v) => {
      const path = [...this.docs.keys()].find((p) => field(this.docs.get(p)!.text, 'id') === v.id) ?? v.id;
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
  async createCollection(id: string, name: string, months: number) {
    this.collections_.push({ id, schema: { name, required_metadata: [], review_interval_months: months } });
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
    const extra = Object.entries(input.fields).map(([k, v]) => `${k}: ${JSON.stringify(v)}\n`).join('');
    const text = `---\nid: ${input.id}\ntitle: ${JSON.stringify(input.title)}\ncollection: ${input.collection}\n${extra}---\n\n## Purpose\n\n## Scope\n\n## Policy statement\n`;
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
    return 1;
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
    this.versions.push({ id: plan.id, text: this.doc(path).text, version: plan.version, at: (this.clock += 60) });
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
    list.push(revision);
    return revision;
  }
  async restoreCheckpoint(path: string, expected: number[], _number: number): Promise<Snapshot> {
    const doc = this.check(path, expected);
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
    return null;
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
  return fake;
}
