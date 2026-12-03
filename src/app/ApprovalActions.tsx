import { useCallback, useEffect, useState } from 'react';
import { useApi } from './api';
import { Banner, Dialog, message } from './ui';
import type { CandidateSupersession, CandidateWithdrawal, Revision } from './types';

type CandidateStatus = {
  number: number;
  captured: boolean;
  digestHex: string | null;
  withdrawal: CandidateWithdrawal | null;
  supersession: CandidateSupersession | null;
  approval: 'none' | 'present' | 'inactive';
  approver: string | null;
};

const toHex = (bytes: number[]) => bytes.map((b) => b.toString(16).padStart(2, '0')).join('');

export function ApprovalActions({
  path,
  docId,
  actor,
  checkpoint,
  revisions,
  dirty,
  blocked,
  onSaveFirst,
  onChanged,
}: {
  path: string;
  docId: string | null;
  actor: string;
  checkpoint: number | null;
  revisions: Revision[];
  dirty: boolean;
  blocked: boolean;
  onSaveFirst: () => Promise<number[] | null>;
  onChanged: () => void;
}) {
  const api = useApi();
  const [selected, setSelected] = useState<number>(checkpoint ?? revisions.at(-1)?.number ?? 1);
  const [status, setStatus] = useState<CandidateStatus | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [withdrawing, setWithdrawing] = useState(false);
  const [reason, setReason] = useState('');
  const [superseding, setSuperseding] = useState(false);
  const [successor, setSuccessor] = useState('');

  useEffect(() => {
    if (checkpoint && revisions.some((r) => r.number === checkpoint)) {
      setSelected(checkpoint);
    } else if (revisions.length > 0) {
      setSelected((cur) => (revisions.some((r) => r.number === cur) ? cur : revisions.at(-1)!.number));
    }
  }, [checkpoint, revisions]);

  const checkStatus = useCallback(
    async (revNumber = selected) => {
      if (!docId || revNumber <= 0) return;
      setBusy(true);
      setError('');
      try {
        let digest: number[] | null = null;
        try {
          digest = await api.candidateDigest(docId, revNumber);
        } catch {
          digest = null;
        }
        if (!digest) {
          setStatus({
            number: revNumber,
            captured: false,
            digestHex: null,
            withdrawal: null,
            supersession: null,
            approval: 'none',
            approver: null,
          });
          return;
        }
        const [withdrawal, supersession] = await Promise.all([
          api.candidateWithdrawal(docId, revNumber).catch(() => null),
          api.candidateSupersession(docId, revNumber).catch(() => null),
        ]);
        let approval: 'none' | 'present' | 'inactive' = 'none';
        let approver: string | null = null;
        try {
          const [, finalApproval] = await api.approvedSnapshot(docId, revNumber);
          approval = 'present';
          approver = finalApproval.actor;
        } catch {
          approval = withdrawal || supersession ? 'inactive' : 'none';
        }
        setStatus({
          number: revNumber,
          captured: true,
          digestHex: toHex(digest),
          withdrawal,
          supersession,
          approval,
          approver,
        });
      } catch (e) {
        setError(message(e));
      } finally {
        setBusy(false);
      }
    },
    [api, docId, selected],
  );

  if (!docId || revisions.length === 0) {
    return (
      <div className="pl-prop-section">
        <p className="pl-muted">Save a restore point or send this document for approval before checking or managing approval candidates.</p>
      </div>
    );
  }

  const valid = Number.isSafeInteger(selected) && selected > 0;
  const actorOk = Boolean(actor.trim());
  const laterRevisions = revisions.filter((r) => r.number > selected);

  async function capture() {
    if (!docId || !valid || !actorOk) return;
    setBusy(true);
    setError('');
    setNotice('');
    try {
      const hash = await onSaveFirst();
      if (!hash) return;
      const digest = await api.captureCandidate(path, selected, hash, actor.trim());
      setNotice(`Approval candidate captured for restore point ${selected}. It is frozen for review and not yet approved.`);
      await checkStatus(selected);
      if (digest.length === 0) setError('Unexpected empty candidate digest.');
      onChanged();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function confirmWithdraw() {
    if (!docId || !valid || !actorOk || !reason.trim()) return;
    setBusy(true);
    setError('');
    setNotice('');
    try {
      await api.withdrawCandidate(docId, selected, actor.trim(), reason.trim());
      setWithdrawing(false);
      setReason('');
      setNotice(`Candidate for restore point ${selected} withdrawn. Existing staff files were not changed.`);
      await checkStatus(selected);
      onChanged();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function confirmSupersede() {
    const nextNum = Number(successor);
    if (!docId || !valid || !actorOk || !Number.isSafeInteger(nextNum) || nextNum <= selected) return;
    setBusy(true);
    setError('');
    setNotice('');
    try {
      await api.supersedeCandidate(docId, selected, nextNum, actor.trim());
      setSuperseding(false);
      setSuccessor('');
      setNotice(`Restore point ${selected} superseded by restore point ${nextNum}. Existing staff files were not changed.`);
      await checkStatus(selected);
      onChanged();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="pl-prop-section" aria-labelledby={`cand-h-${path}`}>
      <h3 id={`cand-h-${path}`}>Approval candidate</h3>
      <label className="pl-field">
        <span>Restore point</span>
        <select
          value={selected}
          disabled={busy}
          onChange={(e) => {
            const n = Number(e.target.value);
            setSelected(n);
            setStatus(null);
            setNotice('');
            setError('');
          }}
        >
          {[...revisions].reverse().map((r) => (
            <option key={r.number} value={r.number}>
              Restore point {r.number} — {r.summary}
            </option>
          ))}
        </select>
      </label>

      <div className="pl-actions-row" style={{ marginTop: 0 }}>
        <button type="button" className="pl-btn pl-btn-small" disabled={busy || !valid} onClick={() => void checkStatus(selected)}>
          Check candidate status
        </button>
        <button type="button" className="pl-btn pl-btn-small" disabled={busy || blocked || !valid || !actorOk || dirty} onClick={() => void capture()}>
          Capture candidate
        </button>
      </div>

      {!actorOk && <p className="pl-muted" style={{ marginTop: 8 }}>Set your name under Settings → General before recording candidate decisions.</p>}
      {error && <div style={{ marginTop: 8 }}><Banner tone="danger">{error}</Banner></div>}
      {notice && <div style={{ marginTop: 8 }}><Banner tone="success">{notice}</Banner></div>}

      {status && status.number === selected && (
        <div className="pl-card" style={{ marginTop: 'var(--space-3)', padding: 'var(--space-3)' }}>
          <dl className="pl-facts" style={{ marginBottom: 'var(--space-2)' }}>
            <dt>Restore point</dt>
            <dd>{status.number}</dd>
            <dt>Candidate</dt>
            <dd>{status.captured ? 'Captured' : 'Not captured'}</dd>
            <dt>Approval</dt>
            <dd>
              {status.approval === 'present'
                ? `Approved${status.approver ? ` by ${status.approver}` : ''}`
                : status.approval === 'inactive'
                  ? 'Inactive'
                  : 'Not approved'}
            </dd>
            {status.withdrawal && (
              <>
                <dt>Withdrawal</dt>
                <dd>
                  Withdrawn by {status.withdrawal.actor}: {status.withdrawal.reason}
                </dd>
              </>
            )}
            {status.supersession && (
              <>
                <dt>Supersession</dt>
                <dd>
                  Superseded by restore point {status.supersession.successor} ({status.supersession.actor})
                </dd>
              </>
            )}
          </dl>
          {status.digestHex && (
            <details className="pl-details">
              <summary>Technical details</summary>
              <p className="pl-mono" style={{ margin: '6px 0 0' }}>
                Candidate SHA-256: {status.digestHex}
              </p>
            </details>
          )}
        </div>
      )}

      <div className="pl-actions-row">
        <button
          type="button"
          className="pl-btn pl-btn-small pl-btn-danger"
          disabled={busy || blocked || !valid || !actorOk}
          onClick={() => {
            setError('');
            setWithdrawing(true);
          }}
        >
          Withdraw candidate…
        </button>
        <button
          type="button"
          className="pl-btn pl-btn-small"
          disabled={busy || blocked || !valid || !actorOk}
          onClick={() => {
            setError('');
            setSuccessor(laterRevisions[0] ? String(laterRevisions[0].number) : '');
            setSuperseding(true);
          }}
        >
          Supersede candidate…
        </button>
      </div>

      {withdrawing && (
        <Dialog
          title={`Withdraw restore point ${selected}`}
          onClose={() => setWithdrawing(false)}
          footer={
            <>
              <button type="button" className="pl-btn" onClick={() => setWithdrawing(false)}>
                Cancel
              </button>
              <button type="button" className="pl-btn pl-btn-danger" disabled={busy || !reason.trim()} onClick={() => void confirmWithdraw()}>
                {busy ? 'Withdrawing…' : 'Confirm withdrawal'}
              </button>
            </>
          }
        >
          <Banner tone="warn">
            Withdrawing this candidate revokes its approval (use Return to draft if you want to unlock and edit the text). Any files already published to staff are not changed.
          </Banner>
          <p>
            Document <strong>{docId}</strong> · Restore point <strong>{selected}</strong> · Recorded as <strong>{actor}</strong>
          </p>
          <label className="pl-field">
            <span>Reason for withdrawal</span>
            <input data-autofocus value={reason} onChange={(e) => setReason(e.target.value)} placeholder="e.g. Superseded by clinical update" />
          </label>
        </Dialog>
      )}

      {superseding && (
        <Dialog
          title={`Supersede restore point ${selected}`}
          onClose={() => setSuperseding(false)}
          footer={
            <>
              <button type="button" className="pl-btn" onClick={() => setSuperseding(false)}>
                Cancel
              </button>
              <button
                type="button"
                className="pl-btn pl-btn-danger"
                disabled={busy || !Number.isSafeInteger(Number(successor)) || Number(successor) <= selected}
                onClick={() => void confirmSupersede()}
              >
                {busy ? 'Recording…' : 'Confirm supersession'}
              </button>
            </>
          }
        >
          <Banner tone="warn">
            Superseding marks restore point {selected} as replaced by a newer captured candidate. Published staff files will not change until you publish the newer version.
          </Banner>
          {laterRevisions.length > 0 ? (
            <label className="pl-field">
              <span>Successor restore point</span>
              <select data-autofocus value={successor} onChange={(e) => setSuccessor(e.target.value)}>
                {laterRevisions.map((r) => (
                  <option key={r.number} value={String(r.number)}>
                    Restore point {r.number} — {r.summary}
                  </option>
                ))}
              </select>
            </label>
          ) : (
            <>
              <p className="pl-muted">Save and capture a newer restore point (higher than {selected}) first, or enter its restore point number.</p>
              <label className="pl-field">
                <span>Successor restore point number</span>
                <input data-autofocus type="number" min={selected + 1} value={successor} onChange={(e) => setSuccessor(e.target.value)} />
              </label>
            </>
          )}
        </Dialog>
      )}
    </section>
  );
}
