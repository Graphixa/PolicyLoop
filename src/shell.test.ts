import { describe, expect, it } from 'vitest';
import { defaultViewForSession, emptySession, primaryNav, viewTitle, type WorkspaceSession } from './shell';

describe('shell navigation contract', () => {
  it('keeps primary nav labels in Australian English without engineering jargon', () => {
    expect(primaryNav.map((item) => item.label)).toEqual([
      'Library',
      'Reviews',
      'Publish',
      'Brand & templates',
      'Workspace',
      'Tools',
    ]);
    expect(primaryNav.every((item) => !/experimental|digest|IPC/i.test(item.label))).toBe(true);
  });

  it('defaults closed sessions to welcome and open sessions to library', () => {
    expect(defaultViewForSession(emptySession)).toBe('welcome');
    expect(defaultViewForSession({ ...emptySession, name: 'Clinic' })).toBe('library');
  });

  it('titles the document view from metadata title when present', () => {
    const session: WorkspaceSession = {
      ...emptySession,
      name: 'Clinic',
      activePath: 'policies/hand-hygiene.md',
      activeId: 'POL-001',
      activeTitle: 'Hand hygiene',
    };
    expect(viewTitle('document', session)).toBe('Hand hygiene');
    expect(viewTitle('welcome', emptySession)).toBe('Welcome');
  });
});
