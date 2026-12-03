import { lazy, Suspense, useEffect, useState } from 'react';
import { useApi } from './api';
import { Banner, message } from './ui';
import type { WorkspaceStatus } from './types';

const Advanced = lazy(() => import('../legacy/LegacyApp').then((m) => ({ default: m.LegacyApp })));

export function Settings({
  workspace,
  actor,
  onActor,
  onSwitch,
}: {
  workspace: WorkspaceStatus;
  actor: string;
  onActor: (name: string) => void;
  onSwitch: () => void;
}) {
  const api = useApi();
  const [pdf, setPdf] = useState<boolean | null>(null);
  const [advanced, setAdvanced] = useState(false);
  const [error, setError] = useState('');
  const [name, setName] = useState(actor);

  useEffect(() => {
    void api.bundledTypst().then((p) => setPdf(!!p), () => setPdf(false));
  }, [api]);

  const reveal = (path: string) => api.openInShell(path, true).catch((e) => setError(message(e)));

  return (
    <div className="pl-page">
      <header className="pl-page-head">
        <h1>Settings</h1>
      </header>
      {error && <Banner tone="danger">{error}</Banner>}

      <section className="pl-section" aria-labelledby="set-you">
        <h2 id="set-you">You</h2>
        <label className="pl-field pl-narrow">
          <span>Your name</span>
          <input value={name} onChange={(e) => setName(e.target.value)} onBlur={() => name.trim() && onActor(name.trim())} />
          <small>Recorded as the person who sent documents for approval and approved them.</small>
        </label>
      </section>

      <section className="pl-section" aria-labelledby="set-ws">
        <h2 id="set-ws">Workspace</h2>
        <dl className="pl-facts">
          <dt>Name</dt>
          <dd>{workspace.name}</dd>
          <dt>Private folder</dt>
          <dd>
            {workspace.source}{' '}
            <button type="button" className="pl-btn pl-btn-small" onClick={() => void reveal(workspace.source)}>
              Show in folder
            </button>
          </dd>
          <dt>Staff folder</dt>
          <dd>
            {workspace.output}{' '}
            <button type="button" className="pl-btn pl-btn-small" onClick={() => void reveal(workspace.output)}>
              Show in folder
            </button>
          </dd>
        </dl>
        <button type="button" className="pl-btn" onClick={onSwitch}>
          Switch workspace
        </button>
      </section>

      <section className="pl-section" aria-labelledby="set-pub">
        <h2 id="set-pub">Publishing</h2>
        <p>{pdf === null ? 'Checking PDF support…' : pdf ? 'PDF output is available. Publishing creates a PDF and a web page.' : 'PDF output is not available on this computer. Publishing creates a web page only.'}</p>
      </section>

      <section className="pl-section" aria-labelledby="set-adv">
        <h2 id="set-adv">Maintenance</h2>
        <p className="pl-muted">Recovery, backups, templates, themes, migrations and other advanced tools.</p>
        <button type="button" className="pl-btn" aria-expanded={advanced} onClick={() => setAdvanced((v) => !v)}>
          {advanced ? 'Hide advanced tools' : 'Show advanced tools'}
        </button>
        {advanced && (
          <div className="pl-advanced">
            <Suspense fallback={<p role="status">Loading…</p>}>
              <Advanced attach={workspace} />
            </Suspense>
          </div>
        )}
      </section>
    </div>
  );
}
