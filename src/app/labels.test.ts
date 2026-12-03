import { describe, expect, it } from 'vitest';
import {
  addMonths,
  daysUntil,
  editedLabel,
  formatDate,
  needsAttention,
  reviewGroup,
  reviewLine,
  slugify,
  suggestId,
  todayIso,
  uniquePath,
  versionCell,
  versionLine,
} from './labels';
import type { DocumentSummary } from './types';

const base: DocumentSummary = {
  path: 'a.md',
  id: 'POL-001',
  title: 'A',
  collection: 'policies',
  owner: null,
  review_date: null,
  review_status: 'missing',
  state: 'draft',
  checkpoint: null,
  edited_since_checkpoint: true,
  last_edited_unix: 0,
  live_version: null,
  live_revision: null,
  published_count: 0,
  next_version: 1,
  duplicate_id: false,
  problem: null,
};

describe('dates', () => {
  it('formats ISO dates the Australian way and leaves unknown text alone', () => {
    expect(formatDate('2026-12-02')).toBe('2 Dec 2026');
    expect(formatDate('2027-01-31')).toBe('31 Jan 2027');
    expect(formatDate('soon')).toBe('soon');
    expect(formatDate(null)).toBe('');
  });

  it('counts whole days and uses the local date', () => {
    expect(daysUntil('2026-12-02', '2026-12-05')).toBe(3);
    expect(daysUntil('2026-12-02', '2026-11-30')).toBe(-2);
    expect(daysUntil('2026-12-02', 'bad')).toBeNull();
    expect(todayIso(new Date(2026, 11, 2, 23, 59))).toBe('2026-12-02');
  });

  it('adds months without overflowing short months', () => {
    expect(addMonths('2026-12-02', 12)).toBe('2027-12-02');
    expect(addMonths('2026-12-31', 2)).toBe('2027-02-28');
    expect(addMonths('2028-01-31', 1)).toBe('2028-02-29');
    expect(addMonths('bad', 1)).toBe('bad');
  });

  it('describes review dates without ambiguity', () => {
    expect(reviewLine('overdue', '2026-11-29', '2026-12-02')).toBe('Overdue by 3 days');
    expect(reviewLine('overdue', '2026-12-01', '2026-12-02')).toBe('Overdue by 1 day');
    expect(reviewLine('due_today', '2026-12-02', '2026-12-02')).toBe('Due today');
    expect(reviewLine('upcoming', '2026-12-12', '2026-12-02')).toBe('Due in 10 days');
    expect(reviewLine('missing', null, '2026-12-02')).toBe('No review date');
    expect(reviewLine('invalid', 'x', '2026-12-02')).toBe('Review date not recognised');
  });

  it('groups review dates into overdue, due within 30 days, later and none', () => {
    const today = '2026-12-02';
    expect(reviewGroup('overdue', '2026-01-01', today)).toBe('overdue');
    expect(reviewGroup('due_today', today, today)).toBe('soon');
    expect(reviewGroup('upcoming', '2027-01-01', today)).toBe('soon');
    expect(reviewGroup('upcoming', '2027-01-02', today)).toBe('later');
    expect(reviewGroup('missing', null, today)).toBe('none');
  });

  it('labels edit times relative to today', () => {
    const now = new Date(2026, 11, 2, 15, 0);
    expect(editedLabel(Math.floor(new Date(2026, 11, 2, 10, 42).getTime() / 1000), now)).toBe('Today, 10:42 am');
    expect(editedLabel(Math.floor(new Date(2026, 11, 1, 9, 0).getTime() / 1000), now)).toBe('Yesterday');
    expect(editedLabel(Math.floor(new Date(2026, 3, 22, 9, 0).getTime() / 1000), now)).toBe('22 Apr 2026');
    expect(editedLabel(0, now)).toBe('—');
  });
});

describe('version wording', () => {
  it('never shows a new version before publication', () => {
    expect(versionLine({ state: 'draft', live_version: null, next_version: 1 })).toBe('Not yet published');
    expect(versionLine({ state: 'draft', live_version: 3, next_version: 4 })).toBe('v3 is live · next is v4');
    expect(versionLine({ state: 'awaiting_approval', live_version: 3, next_version: 4 })).toBe('v3 is live · next is v4');
    expect(versionLine({ state: 'approved', live_version: null, next_version: 1 })).toBe('Will publish as v1');
    expect(versionLine({ state: 'approved', live_version: 3, next_version: 4 })).toBe('Will publish as v4 · v3 is live');
    expect(versionLine({ state: 'published', live_version: 4, next_version: 5 })).toBe('v4 is live');
  });

  it('keeps list cells short', () => {
    expect(versionCell({ state: 'draft', live_version: null, next_version: 1 })).toBe('—');
    expect(versionCell({ state: 'draft', live_version: 2, next_version: 3 })).toBe('v2');
    expect(versionCell({ state: 'approved', live_version: 2, next_version: 3 })).toBe('→ v3');
  });
});

describe('creation helpers', () => {
  it('builds safe, unique file names', () => {
    expect(slugify('Infection prevention & control!')).toBe('infection-prevention-control');
    expect(slugify('Café – Privacy')).toBe('cafe-privacy');
    expect(slugify('***')).toBe('policy');
    expect(uniquePath('Client consent', ['client-consent.md', 'Client-Consent-2.md'])).toBe('client-consent-3.md');
  });

  it('suggests the next ID in a collection', () => {
    expect(suggestId('clinical-care', ['CLI-001', 'CLI-007', 'GOV-009', null])).toBe('CLI-008');
    expect(suggestId('governance', [])).toBe('GOV-001');
  });
});

describe('needs attention', () => {
  it('lists documents awaiting approval, problems and review dates, in a stable order', () => {
    const list: DocumentSummary[] = [
      { ...base, path: 'a.md', title: 'Awaiting', state: 'awaiting_approval' },
      { ...base, path: 'b.md', title: 'Overdue', review_status: 'overdue', review_date: '2026-11-01' },
      { ...base, path: 'c.md', title: 'Soon', review_status: 'upcoming', review_date: '2026-12-20' },
      { ...base, path: 'd.md', title: 'Later', review_status: 'upcoming', review_date: '2028-01-01' },
      { ...base, path: 'e.md', title: 'Broken', problem: 'Revision integrity failure' },
    ];
    expect(needsAttention(list, '2026-12-02').map((a) => `${a.kind}:${a.summary.title}`)).toEqual([
      'awaiting:Awaiting',
      'problem:Broken',
      'overdue:Overdue',
      'due_soon:Soon',
    ]);
  });

  it('shows each document once even when it has several reasons', () => {
    const both: DocumentSummary = { ...base, title: 'Both', state: 'awaiting_approval', review_status: 'overdue', review_date: '2026-11-01' };
    expect(needsAttention([both], '2026-12-02').map((a) => a.kind)).toEqual(['awaiting']);
  });
});
