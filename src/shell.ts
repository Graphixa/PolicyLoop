export type AppView =
  | 'welcome'
  | 'library'
  | 'document'
  | 'reviews'
  | 'publish'
  | 'brand'
  | 'workspace'
  | 'tools';

export type DocumentPane = 'edit' | 'metadata' | 'approve' | 'history';

export type WorkspaceSession = {
  name: string;
  privatePath: string;
  staffPath: string;
  activePath: string | null;
  activeId: string | null;
  activeTitle: string | null;
};

export const emptySession: WorkspaceSession = {
  name: '',
  privatePath: '',
  staffPath: '',
  activePath: null,
  activeId: null,
  activeTitle: null,
};

export const primaryNav: { id: AppView; label: string; needsWorkspace: boolean }[] = [
  { id: 'library', label: 'Library', needsWorkspace: true },
  { id: 'reviews', label: 'Reviews', needsWorkspace: true },
  { id: 'publish', label: 'Publish', needsWorkspace: true },
  { id: 'brand', label: 'Brand & templates', needsWorkspace: true },
  { id: 'workspace', label: 'Workspace', needsWorkspace: false },
  { id: 'tools', label: 'Tools', needsWorkspace: false },
];

export function viewTitle(view: AppView, session: WorkspaceSession): string {
  switch (view) {
    case 'welcome':
      return 'Welcome';
    case 'library':
      return 'Library';
    case 'document':
      return session.activeTitle || session.activePath || 'Document';
    case 'reviews':
      return 'Reviews';
    case 'publish':
      return 'Publish';
    case 'brand':
      return 'Brand & templates';
    case 'workspace':
      return session.name ? 'Workspace' : 'Open workspace';
    case 'tools':
      return 'Tools';
  }
}

export function defaultViewForSession(session: WorkspaceSession): AppView {
  return session.name ? 'library' : 'welcome';
}
