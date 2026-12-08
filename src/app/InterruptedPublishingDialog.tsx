import { useState } from 'react';
import { useApi } from './api';
import { interruptedLine, noResumeLine, noRollBackLine } from './labels';
import type { InterruptedPublication } from './types';
import { Banner, Dialog, message } from './ui';

/**
 * Blocking prompt shown when a workspace opens with unfinished publications (docs/UX_BRIEF.md section 8).
 * The core only lists them; Resume and Roll back call the existing recovery commands.
 */
export function InterruptedPublishingDialog({ items, onChanged, onLater }: { items: InterruptedPublication[]; onChanged: () => Promise<void>; onLater: () => void }) {
  const api = useApi();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  const run = async (action: () => Promise<void>, confirmation?: string) => {
    if (busy || (confirmation && !window.confirm(confirmation))) return;
    setBusy(true);
    setError('');
    try {
      await action();
    } catch (e) {
      setError(message(e));
    } finally {
      try {
        await onChanged();
      } finally {
        setBusy(false);
      }
    }
  };

  // A record that cannot be read has no action. Never trap the administrator behind a prompt they cannot answer.
  const stuck = items.every((i) => !i.can_resume && !i.can_roll_back);

  return (
    <Dialog
      title="Finish or roll back an interrupted publication"
      onClose={onLater}
      blocking
      wide
      footer={
        stuck ? (
          <button type="button" className="pl-btn" onClick={onLater}>
            Decide later
          </button>
        ) : undefined
      }
    >
      <p>
        PolicyLoop stopped while publishing. Staff may be seeing a partly updated set of documents. Nothing has been changed just now. Choose what to do with each publication below.
      </p>
      {error && <Banner tone="danger">That did not finish. {error} Nothing else was changed.</Banner>}
      <ul className="pl-list">
        {items.map((item) => (
          <li key={item.transaction_id} className="pl-interrupted">
            <h3>
              Publication {item.transaction_id}
              {item.files.length > 0 && <span className="pl-muted"> · {item.files.length === 1 ? '1 file' : `${item.files.length} files`}</span>}
            </h3>
            {item.problem ? (
              <p className="pl-muted">This record could not be read ({item.problem}). Nothing was changed. Check it under Settings → Maintenance.</p>
            ) : (
              <>
                <p>{interruptedLine[item.kind]}</p>
                {item.files.length > 0 && <p className="pl-muted">{item.files.join(', ')}</p>}
                {!item.can_roll_back && <p className="pl-muted">{noRollBackLine}</p>}
                {!item.can_resume && <p className="pl-muted">{noResumeLine}</p>}
                <div className="pl-banner-actions">
                  <button type="button" className="pl-btn pl-btn-primary" disabled={busy || !item.can_resume} onClick={() => void run(() => api.resumeInterrupted(item))}>
                    Resume
                  </button>
                  <button
                    type="button"
                    className="pl-btn"
                    disabled={busy || !item.can_roll_back}
                    onClick={() =>
                      void run(
                        () => api.rollBackInterrupted(item),
                        `Roll back publication ${item.transaction_id}? Any files it already changed in the staff folder are put back as they were.`,
                      )
                    }
                  >
                    Roll back
                  </button>
                </div>
              </>
            )}
          </li>
        ))}
      </ul>
      {stuck && <p className="pl-muted">Nothing here can be fixed from this window. Choose Decide later, then inspect these under Settings → Maintenance. Nothing was changed.</p>}
    </Dialog>
  );
}
