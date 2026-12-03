import { useCallback, useEffect, useState } from 'react';
import { useApi } from './api';
import { formatsLabel } from './PublishDialog';
import { chooseTypstExecutable, typstSourceLabel } from './typstChooser';
import { Banner, message } from './ui';
import type { PdfPublishingStatus, TypstStatus } from './types';

/** Settings > General > Publishing: where Typst is, and whether this workspace publishes PDFs. */
export function PublishingSettings() {
  const api = useApi();
  const [typst, setTypst] = useState<TypstStatus | null>(null);
  const [workspace, setWorkspace] = useState<PdfPublishingStatus | null>(null);
  const [typed, setTyped] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [done, setDone] = useState('');

  const refresh = useCallback(async () => {
    const [t, w] = await Promise.all([api.typstStatus(), api.pdfPublishingStatus()]);
    setTypst(t);
    setWorkspace(w);
  }, [api]);

  useEffect(() => {
    refresh().catch((e) => setError(message(e)));
  }, [refresh]);

  async function run(action: () => Promise<string | null>) {
    setBusy(true);
    setError('');
    setDone('');
    try {
      const note = await action();
      await refresh();
      if (note) setDone(note);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  const save = (path: string | null) =>
    run(async () => {
      const status = await api.setTypstPath(path);
      setTyped('');
      return path === null ? 'Chosen Typst location cleared.' : `Typst location saved: ${status.path ?? path}.`;
    });

  const choose = () =>
    run(async () => {
      const picked = await chooseTypstExecutable();
      if (!picked) return null;
      const status = await api.setTypstPath(picked);
      return `Typst location saved: ${status.path ?? picked}.`;
    });

  const enable = () =>
    run(async () => {
      const result = await api.enablePdfPublishing();
      const added = result.files.filter((f) => f.endsWith('.pdf')).length;
      if (result.change === 'already_enabled') return 'This workspace already publishes PDFs.';
      if (result.change === 'migrated') return `PDF publishing is on. ${added === 1 ? 'A PDF was' : `${added} PDFs were`} added to the staff folder.`;
      return 'PDF publishing is on. Documents published from now on include a PDF.';
    });

  const step = workspace?.next_step;
  const count = workspace?.published_documents ?? 0;
  const found = !!typst?.path;

  return (
    <section className="pl-section" aria-labelledby="set-pub">
      <h2 id="set-pub">Publishing</h2>
      <p className="pl-muted">PDFs are made by Typst 0.13.1, a separate program on this computer. Web pages never need it.</p>

      <h3>Typst</h3>
      {typst === null ? (
        <p role="status">Checking for Typst…</p>
      ) : found ? (
        <dl className="pl-facts">
          <dt>Status</dt>
          <dd>Found</dd>
          <dt>Location</dt>
          <dd>{typst.path}</dd>
          <dt>Version</dt>
          <dd>{typst.version}</dd>
          <dt>Found through</dt>
          <dd>{typstSourceLabel[typst.source]}</dd>
        </dl>
      ) : (
        <Banner tone="warn">{typst.reason}</Banner>
      )}
      {typst && typst.rejected.length > 0 && found && (
        <ul className="pl-muted" aria-label="Typst locations that were not used">
          {typst.rejected.map((r) => (
            <li key={r}>{r}</li>
          ))}
        </ul>
      )}
      <div className="pl-actions-row">
        <button type="button" className="pl-btn" disabled={busy} onClick={() => void choose()}>
          Choose Typst location…
        </button>
        {typst?.configured && (
          <button type="button" className="pl-btn" disabled={busy} onClick={() => void save(null)}>
            Clear chosen location
          </button>
        )}
      </div>
      <label className="pl-field pl-narrow">
        <span>Or type the full path to typst.exe</span>
        <input value={typed} onChange={(e) => setTyped(e.target.value)} placeholder="C:\Program Files\PolicyLoop\renderer\typst.exe" disabled={busy} />
        <small>Only Typst 0.13.1 is accepted. It must be the real file, not a shortcut, and outside the private and staff folders. The location is saved for this computer, not in the workspace.</small>
      </label>
      <button type="button" className="pl-btn" disabled={busy || !typed.trim()} onClick={() => void save(typed.trim())}>
        Use this location
      </button>

      <h3>PDF publishing for this workspace</h3>
      {workspace === null ? (
        <p role="status">Checking this workspace…</p>
      ) : step === 'already_enabled' ? (
        <p>This workspace publishes: {formatsLabel(workspace.formats)}.</p>
      ) : step === 'created' ? (
        <p>Nothing has been published yet. When Typst is found, the first publish creates a web page and a PDF for each document.</p>
      ) : (
        <>
          <p>
            This workspace publishes web pages only.{' '}
            {step === 'migrated'
              ? `Enable PDF publishing adds a PDF for each of the ${count} published ${count === 1 ? 'document' : 'documents'} and for everything published afterwards. PDFs are made from the same approved versions; the current web pages stay published, and the change is applied to the staff folder in one recoverable step.`
              : 'No staff files use this setting yet, so enabling PDFs changes nothing in the staff folder; documents published afterwards include a PDF.'}
          </p>
          <button type="button" className="pl-btn pl-btn-primary" disabled={busy || !found} onClick={() => void enable()}>
            Enable PDF publishing
          </button>
          {!found && <p className="pl-muted">Find Typst first.</p>}
        </>
      )}
      {busy && (
        <p role="status" aria-live="polite">
          Working…
        </p>
      )}
      {done && <Banner tone="success">{done}</Banner>}
      {error && <Banner tone="danger">{error}</Banner>}
    </section>
  );
}
