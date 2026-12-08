import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { Icon, type IconName } from '../icons';
import { ApiContext, tauriApi, type Api } from './api';
import { DocumentTab } from './DocumentTab';
import { Home } from './Home';
import { InterruptedPublishingDialog } from './InterruptedPublishingDialog';
import { Library } from './Library';
import { MoveDialog } from './MoveDialog';
import { viewLabel, type View } from './nav';
import { NewPolicyDialog } from './NewPolicyDialog';
import { Published } from './Published';
import { Reviews } from './Reviews';
import { Settings, type SettingsSection } from './Settings';
import { Banner } from './ui';
import { Welcome } from './Welcome';
import { todayIso } from './labels';
import type { CollectionEntry, DocumentSummary, InterruptedPublication, PublishedDocument, RecoveryReport, WorkspaceStatus } from './types';

const navItems: { view: View; icon: IconName }[] = [
  { view: 'home', icon: 'home' },
  { view: 'library', icon: 'library' },
  { view: 'published', icon: 'publish' },
  { view: 'reviews', icon: 'reviews' },
];

const ACTOR_KEY = 'policyloop.actor';
const readActor = () => {
  try {
    return localStorage.getItem(ACTOR_KEY) || 'Administrator';
  } catch {
    return 'Administrator';
  }
};

type DocTab = { path: string; title: string; dirty: boolean };

const tabIdOf = (id: string) => `wstab-${id.replace(/[^\w-]/g, '_')}`;
const panelIdOf = (id: string) => `wspanel-${id.replace(/[^\w-]/g, '_')}`;

export function App({ api = tauriApi }: { api?: Api }) {
  const [booting, setBooting] = useState(true);
  const [workspace, setWorkspace] = useState<WorkspaceStatus | null>(null);
  const [summaries, setSummaries] = useState<DocumentSummary[]>([]);
  const [published, setPublished] = useState<PublishedDocument[]>([]);
  const [collections, setCollections] = useState<CollectionEntry[]>([]);
  const [recovery, setRecovery] = useState<RecoveryReport[]>([]);
  const [interrupted, setInterrupted] = useState<InterruptedPublication[]>([]);
  const [laterChosen, setLaterChosen] = useState(false);
  const [interruptedCheck, setInterruptedCheck] = useState('');
  const [loadError, setLoadError] = useState('');
  const [view, setView] = useState<View>('home');
  const [settingsSection, setSettingsSection] = useState<SettingsSection>('general');
  const [tabs, setTabs] = useState<DocTab[]>([]);
  const [active, setActive] = useState<'workspace' | string>('workspace');
  const [creating, setCreating] = useState(false);
  const [moving, setMoving] = useState<{ from: string; title: string; expected?: number[] } | null>(null);
  const [actor, setActorState] = useState(readActor);
  const today = todayIso();
  const sequence = useRef(0);

  const setActor = useCallback((name: string) => {
    setActorState(name);
    try {
      localStorage.setItem(ACTOR_KEY, name);
    } catch {
      /* storage unavailable: keep the name for this session only */
    }
  }, []);

  const refresh = useCallback(async () => {
    const n = ++sequence.current;
    try {
      const [s, p, c] = await Promise.all([api.summaries(todayIso()), api.published(todayIso()), api.collections()]);
      if (n !== sequence.current) return;
      setSummaries(s);
      setPublished(p);
      setCollections(c);
      setLoadError('');
    } catch (e) {
      if (n === sequence.current) setLoadError(e instanceof Error ? e.message : String(e));
    }
  }, [api]);

  const refreshRecovery = useCallback(async () => {
    try {
      setRecovery(await api.recovery());
    } catch {
      setRecovery([]);
    }
  }, [api]);

  useEffect(() => {
    let alive = true;
    api.status().then(
      (status) => {
        if (!alive) return;
        setWorkspace(status);
        setBooting(false);
      },
      () => alive && setBooting(false),
    );
    return () => {
      alive = false;
    };
  }, [api]);

  const checkInterrupted = useCallback(async () => {
    try {
      setInterrupted(await api.interruptedPublications());
      setInterruptedCheck('');
    } catch (e) {
      setInterrupted([]);
      setInterruptedCheck(e instanceof Error ? e.message : String(e));
    }
  }, [api]);

  useEffect(() => {
    if (!workspace) return;
    void refresh();
    void refreshRecovery();
    setLaterChosen(false);
    void checkInterrupted();
  }, [workspace, refresh, refreshRecovery, checkInterrupted]);

  // After Resume or Roll back, re-read what is still unfinished and what staff can now see.
  const afterRecovery = useCallback(async () => {
    await checkInterrupted();
    await refresh();
    await refreshRecovery();
  }, [checkInterrupted, refresh, refreshRecovery]);

  // Library and the Review dates screen read dates; keep them honest if the app stays open past midnight.
  useEffect(() => {
    const id = window.setInterval(() => void refresh(), 60_000);
    return () => window.clearInterval(id);
  }, [refresh]);

  const collectionMap = useMemo(() => new Map(collections.map((c) => [c.id, c.schema.name])), [collections]);
  const collectionName = useCallback((id: string | null) => (id ? (collectionMap.get(id) ?? id) : '—'), [collectionMap]);
  const byPath = useMemo(() => new Map(summaries.map((s) => [s.path, s])), [summaries]);
  const pathById = useMemo(() => {
    const map = new Map<string, string>();
    for (const s of summaries) if (s.id) map.set(s.id, s.path);
    return map;
  }, [summaries]);
  const pathFor = useCallback((id: string) => pathById.get(id) ?? null, [pathById]);

  const open = useCallback((path: string) => {
    setTabs((t) => (t.some((x) => x.path === path) ? t : [...t, { path, title: path, dirty: false }]));
    setActive(path);
  }, []);

  const close = useCallback(
    (path: string) => {
      const index = tabs.findIndex((x) => x.path === path);
      const tab = tabs[index];
      if (!tab) return;
      if (tab.dirty && !window.confirm(`“${tab.title}” has changes that are not saved. Close it anyway?`)) return;
      const next = tabs.filter((x) => x.path !== path);
      const nextActive = active === path ? ((next[index] ?? next[index - 1])?.path ?? 'workspace') : active;
      const activeEl = document.activeElement;
      const tabNode = document.getElementById(tabIdOf(path))?.parentElement;
      const panelNode = document.getElementById(panelIdOf(path));
      const focusWasInClosed = Boolean(activeEl && (tabNode?.contains(activeEl) || panelNode?.contains(activeEl)));

      setTabs(next);
      if (active === path) setActive(nextActive);
      if (active === path || focusWasInClosed) {
        requestAnimationFrame(() => document.getElementById(tabIdOf(nextActive))?.focus());
      }
    },
    [tabs, active],
  );

  const goto = (next: View, section?: SettingsSection) => {
    setView(next);
    if (section) setSettingsSection(section);
    setActive('workspace');
  };

  const order = useMemo(() => ['workspace', ...tabs.map((t) => t.path)], [tabs]);
  const step = useCallback(
    (dir: 1 | -1) => {
      const next = order[(order.indexOf(active) + dir + order.length) % order.length];
      setActive(next);
      const activeEl = document.activeElement;
      const inTabsOrMain = Boolean(activeEl && (activeEl.closest('[role="tablist"]') || document.getElementById('main')?.contains(activeEl)));
      if (inTabsOrMain) {
        requestAnimationFrame(() => document.getElementById(tabIdOf(next))?.focus());
      }
    },
    [order, active],
  );

  const interruptedOpen = interrupted.length > 0 && !laterChosen;
  useEffect(() => {
    if (!workspace) return;
    const handleGlobalKey = (e: globalThis.KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
      if (creating || interruptedOpen || document.querySelector('[role="dialog"]')) return;
      const key = e.key.toLowerCase();
      if (key === 'w' && active !== 'workspace') {
        e.preventDefault();
        close(active);
      } else if (key === 'n' && !e.shiftKey) {
        e.preventDefault();
        setCreating(true);
      } else if (e.key === 'Tab' || e.key === 'PageDown' || e.key === 'PageUp') {
        e.preventDefault();
        step(e.key === 'PageUp' || e.shiftKey ? -1 : 1);
      }
    };
    window.addEventListener('keydown', handleGlobalKey);
    return () => window.removeEventListener('keydown', handleGlobalKey);
  }, [workspace, creating, interruptedOpen, active, close, step]);

  if (booting) return <div className="pl-app" aria-busy="true" />;

  return (
    <ApiContext.Provider value={api}>
      {!workspace ? (
        <div className="pl-app pl-app-welcome">
          <Welcome onOpened={setWorkspace} />
        </div>
      ) : (
        <div className="pl-app">
          <a className="pl-skip" href="#main">
            Skip to main content
          </a>
          <div className="pl-body">
            <nav className="pl-nav" aria-label="Main">
              <div className="pl-brand">PolicyLoop</div>
              <ul>
                {navItems.map(({ view: v, icon }) => (
                  <li key={v}>
                    <button type="button" className="pl-nav-item" aria-current={active === 'workspace' && view === v ? 'page' : undefined} onClick={() => goto(v)}>
                      <Icon name={icon} />
                      {viewLabel[v]}
                    </button>
                  </li>
                ))}
              </ul>
              <button type="button" className="pl-nav-new" onClick={() => setCreating(true)}>
                <Icon name="plus" />
                New policy
              </button>
              <div className="pl-nav-foot">
                <button type="button" className="pl-nav-item" aria-current={active === 'workspace' && view === 'settings' ? 'page' : undefined} onClick={() => goto('settings')}>
                  <Icon name="tools" />
                  {viewLabel.settings}
                </button>
                <p className="pl-nav-ws" title={workspace.source}>
                  {workspace.name}
                </p>
              </div>
            </nav>

            <div className="pl-main">
              <TabStrip
                label={viewLabel[view]}
                tabs={tabs}
                active={active}
                onSelect={setActive}
                onClose={close}
              />
              <main id="main" className="pl-content" tabIndex={-1} aria-label={active === 'workspace' ? viewLabel[view] : (byPath.get(active)?.title ?? active)}>
                {loadError && <Banner tone="danger">The library could not be loaded. {loadError}</Banner>}
                <div
                  id={panelIdOf('workspace')}
                  role="tabpanel"
                  aria-labelledby={tabIdOf('workspace')}
                  className="pl-view"
                  hidden={active !== 'workspace'}
                >
                  {view === 'home' && (
                    <>
                      {interruptedCheck && (
                        <Banner tone="warn">
                          PolicyLoop could not check for an interrupted publication. {interruptedCheck} Staff files were not changed. Look under Settings → Maintenance before publishing again.
                        </Banner>
                      )}
                      {recovery.length > 0 && (
                        <Banner
                          tone="warn"
                          actions={
                            <button type="button" className="pl-btn pl-btn-small" onClick={() => goto('settings', 'maintenance')}>
                              Open Settings
                            </button>
                          }
                        >
                          PolicyLoop found {recovery.length} interrupted {recovery.length === 1 ? 'save' : 'saves'} from last time. Your documents were not changed. Review them under Settings → Maintenance → Recovery.
                        </Banner>
                      )}
                      <Home workspace={workspace} summaries={summaries} publishedCount={published.length} today={today} onOpen={open} onNew={() => setCreating(true)} onView={(v) => goto(v)} />
                    </>
                  )}
                  {view === 'library' && (
                    <Library
                      summaries={summaries}
                      today={today}
                      collectionName={collectionName}
                      onOpen={open}
                      onNew={() => setCreating(true)}
                      onMove={(s) => setMoving({ from: s.path, title: s.title })}
                    />
                  )}
                  {view === 'published' && (
                    <Published
                      items={published}
                      today={today}
                      collectionName={collectionName}
                      onOpen={open}
                      onRecheck={() => void refresh()}
                      pathFor={pathFor}
                    />
                  )}
                  {view === 'reviews' && <Reviews summaries={summaries} today={today} onOpen={open} onChanged={() => void refresh()} />}
                  {view === 'settings' && (
                    <Settings
                      workspace={workspace}
                      actor={actor}
                      onActor={setActor}
                      summaries={summaries}
                      collections={collections}
                      section={settingsSection}
                      onSectionChange={setSettingsSection}
                      onOpen={open}
                      onChanged={() => void afterRecovery()}
                      onSwitch={() => {
                        if (tabs.some((t) => t.dirty) && !window.confirm('Some documents have unsaved changes. Switch workspace anyway?')) return;
                        void api.closeWorkspace().then(() => {
                          setWorkspace(null);
                          setTabs([]);
                          setActive('workspace');
                          setView('home');
                          setSettingsSection('general');
                          setSummaries([]);
                          setPublished([]);
                          setInterrupted([]);
                          setInterruptedCheck('');
                        });
                      }}
                    />
                  )}
                </div>
                {tabs.map((tab) => (
                  <DocumentTab
                    key={tab.path}
                    path={tab.path}
                    tabId={tabIdOf(tab.path)}
                    panelId={panelIdOf(tab.path)}
                    summary={byPath.get(tab.path)}
                    visible={active === tab.path}
                    today={today}
                    actor={actor}
                    collectionName={collectionName}
                    onChanged={() => void refresh()}
                    onMeta={({ title, dirty }) =>
                      setTabs((t) => t.map((x) => (x.path === tab.path && (x.title !== title || x.dirty !== dirty) ? { ...x, title, dirty } : x)))
                    }
                    onPublished={() => void refresh()}
                    onMove={(from, title, expected) => setMoving({ from, title, expected })}
                  />
                ))}
              </main>
            </div>
          </div>
          {interruptedOpen && <InterruptedPublishingDialog items={interrupted} onChanged={afterRecovery} onLater={() => setLaterChosen(true)} />}
          {moving && (
            <MoveDialog
              from={moving.from}
              expected={moving.expected}
              title={moving.title}
              onClose={() => setMoving(null)}
              onMoved={(from, to) => {
                setTabs((t) => t.map((x) => (x.path === from ? { ...x, path: to } : x)));
                setActive((cur) => (cur === from ? to : cur));
                void refresh();
              }}
            />
          )}
          {creating && (
            <NewPolicyDialog
              summaries={summaries}
              today={today}
              defaultOwner=""
              onClose={() => setCreating(false)}
              onCreated={(path) => {
                setCreating(false);
                void refresh().then(() => open(path));
              }}
            />
          )}
        </div>
      )}
    </ApiContext.Provider>
  );
}

function TabStrip({
  label,
  tabs,
  active,
  onSelect,
  onClose,
}: {
  label: string;
  tabs: DocTab[];
  active: string;
  onSelect: (id: string) => void;
  onClose: (path: string) => void;
}) {
  const ids = ['workspace', ...tabs.map((t) => t.path)];
  const move = (e: KeyboardEvent, current: string) => {
    const i = ids.indexOf(current);
    let next = -1;
    if (e.key === 'ArrowRight') next = (i + 1) % ids.length;
    else if (e.key === 'ArrowLeft') next = (i - 1 + ids.length) % ids.length;
    else if (e.key === 'Home') next = 0;
    else if (e.key === 'End') next = ids.length - 1;
    if (next < 0) return;
    e.preventDefault();
    onSelect(ids[next]);
    requestAnimationFrame(() => document.getElementById(tabIdOf(ids[next]))?.focus());
  };
  return (
    <div className="pl-tabs" role="tablist" aria-label="Open items">
      <div className={`pl-tab pl-tab-pinned${active === 'workspace' ? ' is-active' : ''}`}>
        <button
          type="button"
          role="tab"
          id={tabIdOf('workspace')}
          aria-controls={panelIdOf('workspace')}
          aria-selected={active === 'workspace'}
          tabIndex={active === 'workspace' ? 0 : -1}
          onClick={() => onSelect('workspace')}
          onKeyDown={(e) => move(e, 'workspace')}
        >
          <Icon name="home" size={16} />
          {label}
        </button>
      </div>
      {tabs.map((tab) => (
        <div key={tab.path} className={`pl-tab${active === tab.path ? ' is-active' : ''}`}>
          <button
            type="button"
            role="tab"
            id={tabIdOf(tab.path)}
            aria-controls={panelIdOf(tab.path)}
            aria-selected={active === tab.path}
            tabIndex={active === tab.path ? 0 : -1}
            onClick={() => onSelect(tab.path)}
            onKeyDown={(e) => move(e, tab.path)}
            title={tab.title}
          >
            <span className="pl-tab-title">{tab.title}</span>
            {tab.dirty && <span className="pl-tab-dirty" role="img" aria-label="Unsaved changes" />}
          </button>
          <button type="button" className="pl-tab-close" aria-label={`Close ${tab.title}`} onClick={() => onClose(tab.path)}>
            ×
          </button>
        </div>
      ))}
    </div>
  );
}
