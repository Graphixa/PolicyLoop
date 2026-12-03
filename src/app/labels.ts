import type { DocState, DocumentSummary, InterruptedKind, ReviewStatus } from './types';

// Vocabulary is fixed in docs/UX_BRIEF.md section 3. "Review" is reserved for review dates.
export const stateLabel: Record<DocState, string> = {
  draft: 'Draft',
  awaiting_approval: 'Awaiting approval',
  approved: 'Approved',
  published: 'Published',
};

export type PrimaryAction = 'send' | 'approve' | 'publish' | 'new_draft';
export const primaryActionFor: Record<DocState, { action: PrimaryAction; label: string }> = {
  draft: { action: 'send', label: 'Send for approval' },
  awaiting_approval: { action: 'approve', label: 'Approve' },
  approved: { action: 'publish', label: 'Publish' },
  published: { action: 'new_draft', label: 'Create new draft' },
};

/** Plain-language account of an unfinished publication, by how far it got (docs/UX_BRIEF.md section 8). */
export const interruptedLine: Record<InterruptedKind, string> = {
  prepared: 'This publication was prepared but not published. The staff folder has not been changed.',
  commit_started: 'Publishing started and may have stopped part-way, so some files may already be in the staff folder. Resume adds the missing files and never overwrites a file that is different.',
  lifecycle: 'An update to the published documents started and stopped part-way. Resume finishes it. Roll back puts the earlier files back.',
  replacement: 'A replacement of the published documents started and stopped part-way. Resume finishes it. Roll back puts the earlier files back.',
};
export const noRollBackLine = 'Roll back is not available once publishing has started. Resume to finish it.';
export const noResumeLine = 'There is nothing to resume. Roll back discards the unfinished publication.';

export function recoveryStatusDescription(status: string): string {
  switch (status) {
    case 'ReplacementPresent':
      return 'The newer save is currently on disk. You can put the earlier version back (your newer version will be kept in recovery files).';
    case 'OriginalPresent':
      return 'The document on disk already matches the earlier version.';
    case 'Diverged':
      return 'The document changed again afterwards, so automatic restore is unavailable. Inspect it in the editor.';
    case 'LegacyRecord':
      return 'Older recovery record without a replacement check; inspect manually.';
    case 'Unavailable':
      return 'The document could not be read from disk.';
    default:
      return status;
  }
}

export const isReadOnly = (state: DocState) => state !== 'draft';

const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** `2026-12-02` -> `2 Dec 2026`. Unknown text is returned unchanged. */
export function formatDate(iso: string | null | undefined): string {
  const match = iso ? /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso) : null;
  if (!match) return iso ?? '';
  return `${Number(match[3])} ${months[Number(match[2]) - 1] ?? match[2]} ${match[1]}`;
}

export function todayIso(now = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

function dayNumber(iso: string): number | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso);
  return match ? Date.UTC(Number(match[1]), Number(match[2]) - 1, Number(match[3])) / 86_400_000 : null;
}

/** Whole days from `today` to `iso` (negative when past). Null when either is not a date. */
export function daysUntil(today: string, iso: string | null | undefined): number | null {
  const a = dayNumber(today);
  const b = iso ? dayNumber(iso) : null;
  return a === null || b === null ? null : b - a;
}

/** `2026-12-31` + 2 months -> `2027-02-28` (clamped to the last day of the month). */
export function addMonths(iso: string, months: number): string {
  const day = dayNumber(iso);
  if (day === null) return iso;
  const d = new Date(day * 86_400_000);
  const target = new Date(Date.UTC(d.getUTCFullYear(), d.getUTCMonth() + months, 1));
  const last = new Date(Date.UTC(target.getUTCFullYear(), target.getUTCMonth() + 1, 0)).getUTCDate();
  target.setUTCDate(Math.min(d.getUTCDate(), last));
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${target.getUTCFullYear()}-${pad(target.getUTCMonth() + 1)}-${pad(target.getUTCDate())}`;
}

const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? '' : 's'}`;

export function reviewLine(status: ReviewStatus, reviewDate: string | null, today: string): string {
  const days = daysUntil(today, reviewDate);
  if (status === 'missing') return 'No review date';
  if (status === 'invalid' || days === null) return 'Review date not recognised';
  if (days < 0) return `Overdue by ${plural(-days, 'day')}`;
  if (days === 0) return 'Due today';
  return `Due in ${plural(days, 'day')}`;
}

export type ReviewGroup = 'overdue' | 'soon' | 'later' | 'none';
export const dueSoonDays = 30;
export function reviewGroup(status: ReviewStatus, reviewDate: string | null, today: string): ReviewGroup {
  if (status === 'missing' || status === 'invalid') return 'none';
  if (status === 'overdue') return 'overdue';
  const days = daysUntil(today, reviewDate);
  return days !== null && days <= dueSoonDays ? 'soon' : 'later';
}

/** One calm line that never mixes up what is live with what is next. */
export function versionLine(s: Pick<DocumentSummary, 'state' | 'live_version' | 'next_version'>): string {
  const live = s.live_version;
  switch (s.state) {
    case 'published':
      return live ? `v${live} is live` : 'Published';
    case 'approved':
      return live ? `Will publish as v${s.next_version} · v${live} is live` : `Will publish as v${s.next_version}`;
    default:
      return live ? `v${live} is live · next is v${s.next_version}` : 'Not yet published';
  }
}

/** Short cell text for lists. */
export function versionCell(s: Pick<DocumentSummary, 'state' | 'live_version' | 'next_version'>): string {
  if (s.state === 'approved') return `→ v${s.next_version}`;
  return s.live_version ? `v${s.live_version}` : '—';
}

export function editedLabel(unix: number, now = new Date()): string {
  if (!unix) return '—';
  const when = new Date(unix * 1000);
  const dayStart = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const diff = Math.round((dayStart(now) - dayStart(when)) / 86_400_000);
  if (diff === 0) {
    const h = when.getHours();
    const minutes = String(when.getMinutes()).padStart(2, '0');
    return `Today, ${h % 12 === 0 ? 12 : h % 12}:${minutes} ${h < 12 ? 'am' : 'pm'}`;
  }
  if (diff === 1) return 'Yesterday';
  return `${when.getDate()} ${months[when.getMonth()]} ${when.getFullYear()}`;
}

export function dateLabel(unix: number): string {
  if (!unix) return '—';
  const d = new Date(unix * 1000);
  return `${d.getDate()} ${months[d.getMonth()]} ${d.getFullYear()}`;
}

export function slugify(title: string): string {
  const slug = title
    .normalize('NFKD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 60);
  return slug || 'policy';
}

export function uniquePath(title: string, existing: string[]): string {
  const taken = new Set(existing.map((p) => p.toLowerCase()));
  const base = slugify(title);
  let candidate = `${base}.md`;
  for (let n = 2; taken.has(candidate); n += 1) candidate = `${base}-${n}.md`;
  return candidate;
}

/** `clinical-care` + existing IDs -> `CLI-003` style suggestion. */
export function suggestId(collectionId: string, ids: (string | null)[]): string {
  const prefix = (collectionId.replace(/[^A-Za-z]/g, '').slice(0, 3) || 'POL').toUpperCase();
  const used = ids
    .map((id) => new RegExp(`^${prefix}-(\\d+)$`).exec(id ?? ''))
    .map((m) => (m ? Number(m[1]) : 0));
  return `${prefix}-${String(Math.max(0, ...used) + 1).padStart(3, '0')}`;
}

/** Documents that need the administrator's attention, in a stable order. */
export type Attention = { kind: 'awaiting' | 'overdue' | 'due_soon' | 'problem'; summary: DocumentSummary };
export function needsAttention(list: DocumentSummary[], today: string): Attention[] {
  const out: Attention[] = [];
  const seen = new Set<string>();
  for (const s of list) {
    if (s.problem) {
      out.push({ kind: 'problem', summary: s });
      seen.add(s.path);
    } else if (s.state === 'awaiting_approval') {
      out.push({ kind: 'awaiting', summary: s });
      seen.add(s.path);
    }
  }
  const todayDay = dayNumber(today);
  for (const s of list) {
    if (seen.has(s.path)) continue; // one row per document; the more urgent reason wins
    if (s.review_status === 'missing' || s.review_status === 'invalid') continue;
    if (s.review_status === 'overdue') {
      out.push({ kind: 'overdue', summary: s });
      continue;
    }
    const revDay = s.review_date ? dayNumber(s.review_date) : null;
    if (todayDay !== null && revDay !== null && revDay - todayDay <= dueSoonDays) {
      out.push({ kind: 'due_soon', summary: s });
    }
  }
  return out;
}
