import type { ReactNode } from 'react';
import { primaryNav, viewTitle, type AppView, type WorkspaceSession } from './shell';
import { Icon } from './icons';

export function AppShell({
  view,
  onNavigate,
  session,
  dirty,
  visual,
  children,
}: {
  view: AppView;
  onNavigate: (view: AppView) => void;
  session: WorkspaceSession;
  dirty: boolean;
  visual: boolean;
  children: ReactNode;
}) {
  const open = !!session.name;
  const skipTarget = view === 'document' ? '#document-editor' : '#main-stage';
  // The welcome composition carries its own heading; the page title stays in the DOM for assistive technology.
  const quiet = view === 'welcome' || (view === 'workspace' && !open);

  return (
    <div className="app-shell">
      <a className="skip-link" href={skipTarget}>Skip to main content</a>
      <header className="app-topbar">
        <div className="brand-block">
          <p className="brand-mark">PolicyLoop</p>
          <span className="preview-badge" title="Pre-1.0 build">Preview</span>
        </div>
        <div className="topbar-meta">
          <p className="workspace-name">{open ? session.name : 'No workspace open'}</p>
          <p className="local-indicator">On this PC</p>
          {dirty && <p className="dirty-chip" role="status">Unsaved changes</p>}
          {visual && <p className="mode-chip" role="status">Visual edit</p>}
        </div>
      </header>
      <div className="app-body">
        <nav className="app-nav" aria-label="Primary">
          {open && session.activePath && (
            <button
              type="button"
              className={view === 'document' ? 'nav-item is-active' : 'nav-item'}
              aria-current={view === 'document' ? 'page' : undefined}
              onClick={() => onNavigate('document')}
            >
              <Icon name="document" />
              Document
            </button>
          )}
          {primaryNav.map((item) => {
            const disabled = item.needsWorkspace && !open;
            const target = !open && item.id === 'workspace' ? 'welcome' : item.id;
            const active = view === item.id || (view === 'welcome' && item.id === 'workspace');
            return (
              <button
                key={item.id}
                type="button"
                className={active ? 'nav-item is-active' : 'nav-item'}
                aria-current={active ? 'page' : undefined}
                disabled={disabled}
                onClick={() => onNavigate(target)}
              >
                <Icon name={item.id} />
                {item.label}
              </button>
            );
          })}
        </nav>
        <div className="app-stage">
          <div className={quiet ? 'context-bar is-quiet' : 'context-bar'}>
            <h1 className="screen-title">{viewTitle(view, session)}</h1>
            {session.activePath && view === 'document' && (
              <p className="context-path">{session.activePath}{session.activeId ? ` · ${session.activeId}` : ''}</p>
            )}
          </div>
          <main id="main-stage" className="main-stage" tabIndex={-1}>
            {children}
          </main>
        </div>
      </div>
    </div>
  );
}
