import { useEffect, useState } from 'react';
import { useApi } from './api';
import { Banner, Dialog, message } from './ui';
import type { PublishPlan, PublishResult } from './types';

type Step = 'checking' | 'preview' | 'publishing' | 'done' | 'failed';

/**
 * Publish: Check -> Preview (exactly what staff will see) -> Confirm -> Result.
 * The result stays on screen until dismissed so the administrator can open the files.
 */
export function PublishDialog({
  path,
  hash,
  title,
  onClose,
  onPublished,
}: {
  path: string;
  hash: number[];
  title: string;
  onClose: () => void;
  onPublished: (result: PublishResult) => void;
}) {
  const api = useApi();
  const [step, setStep] = useState<Step>('checking');
  const [plan, setPlan] = useState<PublishPlan | null>(null);
  const [result, setResult] = useState<PublishResult | null>(null);
  const [error, setError] = useState('');
  const [renderer, setRenderer] = useState<string | null>(null);

  useEffect(() => {
    let alive = true;
    (async () => {
      try {
        const typst = await api.bundledTypst();
        if (!alive) return;
        setRenderer(typst);
        const next = await api.publishPlan(path, hash, typst ? { renderer: typst } : {});
        if (!alive) return;
        setPlan(next);
        setStep('preview');
      } catch (e) {
        if (!alive) return;
        setError(message(e));
        setStep('failed');
      }
    })();
    return () => {
      alive = false;
    };
  }, [api, path, hash]);

  async function publish() {
    setStep('publishing');
    try {
      const done = await api.publish(path, hash, renderer ? { renderer } : {});
      setResult(done);
      setStep('done');
      onPublished(done);
    } catch (e) {
      setError(message(e));
      setStep('failed');
    }
  }

  const footer =
    step === 'preview' && plan ? (
      <>
        <button type="button" className="pl-btn" onClick={onClose}>
          Cancel
        </button>
        <button type="button" className="pl-btn pl-btn-primary" onClick={() => void publish()}>
          Publish v{plan.version}
        </button>
      </>
    ) : step === 'done' || step === 'failed' ? (
      <button type="button" className="pl-btn pl-btn-primary" data-autofocus onClick={onClose}>
        Close
      </button>
    ) : undefined;

  return (
    <Dialog title={`Publish ${title}`} onClose={step === 'publishing' ? () => undefined : onClose} wide footer={footer}>
      {step === 'checking' && (
        <p role="status" aria-live="polite" aria-atomic="true">
          Checking the approved document…
        </p>
      )}
      {step === 'publishing' && (
        <p role="status" aria-live="polite" aria-atomic="true">
          Publishing. Please keep PolicyLoop open.
        </p>
      )}
      {step === 'failed' && (
        <>
          <Banner tone="danger">Nothing was published. {error}</Banner>
          <p className="pl-muted">Staff still see the previous version, if there was one.</p>
        </>
      )}
      {step === 'preview' && plan && (
        <div className="pl-publish">
          <ol className="pl-steps" aria-label="Publishing steps">
            <li className="is-done">Checked</li>
            <li className="is-current" aria-current="step">
              Preview
            </li>
            <li>Publish</li>
          </ol>
          <dl className="pl-facts">
            <dt>Version</dt>
            <dd>{plan.previous_version ? `v${plan.previous_version} → v${plan.version}` : `v${plan.version} (first version)`}</dd>
            <dt>Staff folder</dt>
            <dd>{plan.output_folder}</dd>
            <dt>Files</dt>
            <dd>{plan.files.join(', ')}</dd>
          </dl>
          {!plan.formats.includes('pdf') && <Banner tone="info">PDF output is not available on this computer, so only the web page will be published.</Banner>}
          {plan.replaces_existing && (
            <Banner tone="info">This replaces v{plan.previous_version}. The earlier version is archived and can be recovered.</Banner>
          )}
          <h3>What staff will see</h3>
          <iframe className="pl-preview" title="Preview of the published document" sandbox="" srcDoc={plan.html} />
        </div>
      )}
      {step === 'done' && result && (
        <div role="status" aria-live="polite" aria-atomic="true">
          <Banner tone="success">
            <strong>
              {title} v{result.version} is now live for staff.
            </strong>
          </Banner>
          <dl className="pl-facts">
            <dt>Files</dt>
            <dd>{result.files.join(', ')}</dd>
            <dt>Folder</dt>
            <dd>{result.output_folder}</dd>
          </dl>
          <button type="button" className="pl-btn" onClick={() => void api.openInShell(result.output_folder, true)}>
            Show in folder
          </button>
        </div>
      )}
    </Dialog>
  );
}
