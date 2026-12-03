import { useCallback, useEffect, useState } from 'react';
import { useApi } from './api';
import { todayIso } from './labels';
import { Banner, Dialog, message } from './ui';
import type { DocumentSummary, ManifestChange, OutputProfile, PublicationImpactReport, ThemeConfig } from './types';

let pubSeq = 0;
function makeTxId(prefix: string): string {
  pubSeq += 1;
  return `${prefix}-${Date.now().toString(36)}-${pubSeq}`.toLowerCase().replace(/[^a-z0-9_-]/g, '-').slice(0, 80);
}

type EligibleItem = {
  id: string;
  title: string;
  revision: number;
  note: string;
  checked: boolean;
};

type ExcludedItem = {
  path: string;
  title: string;
  reason: string;
};

export function RebuildDialog({
  mode,
  onClose,
  onCompleted,
}: {
  mode: 'batch' | 'theme';
  onClose: () => void;
  onCompleted: () => void;
}) {
  const api = useApi();
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [impact, setImpact] = useState<PublicationImpactReport[]>([]);
  const [themes, setThemes] = useState<Record<string, ThemeConfig>>({});
  const [profiles, setProfiles] = useState<OutputProfile[]>([]);
  const [selectedTheme, setSelectedTheme] = useState('default');
  const [selectedProfile, setSelectedProfile] = useState('staff');
  const [renderer, setRenderer] = useState<string | null>(null);
  const [eligible, setEligible] = useState<EligibleItem[]>([]);
  const [excluded, setExcluded] = useState<ExcludedItem[]>([]);
  const [allowRemoval, setAllowRemoval] = useState(false);
  const [removalPreview, setRemovalPreview] = useState<ManifestChange[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<{ title: string; transactions: string[]; files: string[]; theme: string } | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError('');
    try {
      const [impactList, themeMap, profileList, typstPath, summaryList] = await Promise.all([
        api.currentImpact(),
        api.listThemes(),
        mode === 'batch' ? api.listProfiles() : Promise.resolve<OutputProfile[]>([]),
        api.bundledTypst().catch(() => null),
        mode === 'batch' ? api.summaries(todayIso()) : Promise.resolve<DocumentSummary[]>([]),
      ]);
      setImpact(impactList);
      setThemes(themeMap);
      const themeIds = Object.keys(themeMap).sort();
      setSelectedTheme(themeMap.default ? 'default' : (themeIds[0] ?? 'default'));
      setProfiles(profileList);
      if (profileList.length > 0) {
        let activeProfile: string | undefined;
        if (impactList.length === 1) {
          activeProfile = await api
            .publicationPlan(impactList[0].transaction_id)
            .then((j) => j.manifest.profile)
            .catch(() => undefined);
        }
        setSelectedProfile(activeProfile && profileList.some((p) => p.name === activeProfile) ? activeProfile : (profileList.find((p) => p.name === 'staff')?.name ?? profileList[0].name));
      }
      setRenderer(typstPath);

      if (mode === 'batch') {
        const ok: EligibleItem[] = [];
        const skip: ExcludedItem[] = [];
        const seenIds = new Set<string>();
        for (const s of summaryList) {
          if (s.problem || !s.id || s.duplicate_id) {
            skip.push({ path: s.path, title: s.title, reason: s.problem ?? (s.duplicate_id ? 'Duplicate document ID' : 'Missing ID') });
            continue;
          }
          if (seenIds.has(s.id)) continue;
          const rev = s.state === 'approved' && s.checkpoint ? s.checkpoint : s.live_revision;
          if (!rev) {
            skip.push({
              path: s.path,
              title: s.title,
              reason: s.state === 'awaiting_approval' ? 'Awaiting approval — drafts cannot be published' : 'Draft only — not yet approved',
            });
            continue;
          }
          try {
            await api.approvedSnapshot(s.id, rev);
            seenIds.add(s.id);
            const note =
              s.state === 'approved'
                ? s.live_version
                  ? `Approved revision ${rev} (replaces v${s.live_version})`
                  : `Approved revision ${rev} (new)`
                : s.edited_since_checkpoint
                  ? `Live revision ${rev} (newer draft changes excluded)`
                  : `Live revision ${rev}`;
            ok.push({ id: s.id, title: s.title, revision: rev, note, checked: true });
          } catch {
            skip.push({ path: s.path, title: s.title, reason: 'Approval inactive or withdrawn' });
          }
        }
        setEligible(ok);
        setExcluded(skip);
      }
    } catch (e) {
      setError(message(e));
    } finally {
      setLoading(false);
    }
  }, [api, mode]);

  useEffect(() => {
    void load();
  }, [load]);

  const themeIds = Object.keys(themes).sort();
  const effectiveThemes = themeIds.length > 0 ? themeIds : ['default'];

  async function ensureThemeExists(themeName: string) {
    if (themes[themeName]) return;
    if (themeName !== 'default') throw new Error(`Theme “${themeName}” does not exist.`);
    await api.createTheme('default', "schema_version: 1\ntokens:\n  brand: PolicyLoop\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18\n");
  }

  async function runThemeRebuild() {
    setBusy(true);
    setError('');
    const txs: string[] = [];
    const written: string[] = [];
    try {
      await ensureThemeExists(selectedTheme);
      for (const report of impact) {
        const prevId = report.transaction_id;
        const needsPdf = report.artifacts.some((a) => a.output_name.endsWith('.pdf'));
        const txRenderer = needsPdf ? renderer : null;
        if (needsPdf && !txRenderer) throw new Error('PDF output needs Typst 0.13.1. Configure Typst under Settings → Publishing first.');
        const nextId = makeTxId('theme');
        let reserved = false;
        try {
          await api.publicationRebuild(prevId, nextId, selectedTheme, txRenderer);
          const journal = await api.publicationPlan(nextId);
          for (const entry of journal.manifest.entries) {
            if (entry.output_name.endsWith('.pdf')) {
              await api.publicationStagePdf(nextId, entry.output_name, selectedTheme, txRenderer!);
            } else {
              await api.publicationStageHtml(nextId, entry.output_name, selectedTheme);
            }
          }
          await api.publicationSeal(nextId);
          await api.publicationArchive(nextId);
          await api.publicationReady(nextId, txRenderer);
          await api.publicationReplacementCheck(prevId, nextId, txRenderer);
          await api.publicationReplacementReserve(prevId, nextId, txRenderer);
          reserved = true;
          await api.publicationReplacementExecute(nextId, txRenderer);
          txs.push(nextId);
          written.push(...journal.manifest.entries.map((e) => e.output_name));
        } catch (e) {
          if (!reserved) {
            await api.publicationAbort(nextId).catch(() => {});
            throw e;
          }
          throw new Error(`${message(e)} Transaction ${nextId} was reserved — check Settings → Maintenance to resume or roll back.`);
        }
      }
      setResult({
        title: 'Branding applied to published documents',
        transactions: txs,
        files: written,
        theme: selectedTheme,
      });
      onCompleted();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }

  async function runBatchRebuild() {
    const picked = eligible.filter((i) => i.checked);
    if (picked.length === 0) return;
    if (impact.length > 1) {
      setError('Multiple independent legacy publications currently exist. Use Apply branding for existing transactions or publish individual documents.');
      return;
    }
    setBusy(true);
    setError('');
    setRemovalPreview(null);
    const txId = makeTxId('batch');
    let reserved = false;
    try {
      let profileName = selectedProfile;
      let chosenProfile = profiles.find((p) => p.name === profileName);
      if (!chosenProfile) {
        chosenProfile = { schema_version: 1, name: 'staff', html: true, pdf: false };
        await api.createProfile(chosenProfile);
        profileName = chosenProfile.name;
      }
      const txRenderer = chosenProfile.pdf ? renderer : null;
      if (chosenProfile.pdf && !txRenderer) {
        throw new Error(`Profile “${chosenProfile.name}” includes PDFs, but Typst 0.13.1 was not found.`);
      }
      await ensureThemeExists(selectedTheme);
      const selection = picked.map((p) => ({ id: p.id, revision: p.revision }));
      const journal = await api.publicationPrepare(txId, profileName, selectedTheme, selection, txRenderer);
      for (const entry of journal.manifest.entries) {
        if (entry.output_name.endsWith('.pdf')) {
          await api.publicationStagePdf(txId, entry.output_name, selectedTheme, txRenderer!);
        } else {
          await api.publicationStageHtml(txId, entry.output_name, selectedTheme);
        }
      }
      await api.publicationSeal(txId);
      await api.publicationArchive(txId);
      await api.publicationReady(txId, txRenderer);

      if (impact.length === 1) {
        const prevId = impact[0].transaction_id;
        const changes = await api.publicationManifestChanges(prevId, txId);
        const removals = changes.filter((c) => c.kind === 'removed');
        if (removals.length > 0 && !allowRemoval) {
          await api.publicationAbort(txId).catch(() => {});
          setRemovalPreview(removals);
          setBusy(false);
          return;
        }
        await api.lifecycleReserve(prevId, txId, allowRemoval, txRenderer);
        reserved = true;
        await api.lifecycleApply(txId, false, allowRemoval, txRenderer);
      } else {
        await api.publicationCommit(txId, txRenderer);
      }

      setResult({
        title: 'Published library rebuilt',
        transactions: [txId],
        files: journal.manifest.entries.map((e) => e.output_name),
        theme: selectedTheme,
      });
      onCompleted();
    } catch (e) {
      if (!reserved) {
        await api.publicationAbort(txId).catch(() => {});
      }
      setError(
        reserved
          ? `${message(e)} Publication ${txId} was reserved — check Settings → Maintenance to resume or roll back.`
          : message(e),
      );
    } finally {
      setBusy(false);
    }
  }

  const themeBlocked =
    mode === 'theme' &&
    (impact.length === 0 ||
      impact.some(
        (r) =>
          Boolean(r.error) ||
          r.artifacts.some((a) => a.requires_review) ||
          (aRequiresPdf(r) && !renderer),
      ));

  const chosenBatchProfile = profiles.find((p) => p.name === selectedProfile);
  const batchPdfMissing = Boolean(chosenBatchProfile?.pdf && !renderer);

  return (
    <Dialog
      title={mode === 'theme' ? 'Apply branding to published documents' : 'Rebuild all published documents'}
      wide
      onClose={onClose}
      footer={
        result ? (
          <button type="button" className="pl-btn pl-btn-primary" onClick={onClose}>
            Done
          </button>
        ) : (
          <>
            <button type="button" className="pl-btn" disabled={busy} onClick={onClose}>
              Cancel
            </button>
            {mode === 'theme' ? (
              <button type="button" className="pl-btn pl-btn-primary" disabled={loading || busy || themeBlocked} onClick={() => void runThemeRebuild()}>
                {busy ? 'Applying branding…' : 'Apply branding'}
              </button>
            ) : (
              <button
                type="button"
                className="pl-btn pl-btn-primary"
                disabled={loading || busy || eligible.filter((i) => i.checked).length === 0 || batchPdfMissing || impact.length > 1}
                onClick={() => void runBatchRebuild()}
              >
                {busy ? 'Publishing…' : `Publish ${eligible.filter((i) => i.checked).length} selected`}
              </button>
            )}
          </>
        )
      }
    >
      {loading && <p role="status">Checking current publications and dependencies…</p>}
      {error && <Banner tone="danger">{error}</Banner>}

      {result && (
        <>
          <Banner tone="success">
            <strong>{result.title}.</strong> Theme <strong>{result.theme}</strong> was used for {result.files.length}{' '}
            {result.files.length === 1 ? 'file' : 'files'}.
          </Banner>
          <dl className="pl-facts">
            <dt>Transaction ID</dt>
            <dd className="pl-mono">{result.transactions.join(', ')}</dd>
            <dt>Theme</dt>
            <dd>{result.theme}</dd>
            <dt>Files written</dt>
            <dd className="pl-mono">{result.files.join(', ') || 'None'}</dd>
          </dl>
        </>
      )}

      {!loading && !result && mode === 'theme' && (
        <>
          <p className="pl-muted">
            Re-renders currently published documents with a selected theme using their already-approved snapshots and pinned dependencies. Drafts are never included.
          </p>
          {impact.length === 0 ? (
            <Banner tone="info">Nothing is currently published to staff.</Banner>
          ) : (
            <>
              <label className="pl-field pl-narrow">
                <span>Theme to apply</span>
                <select value={selectedTheme} disabled={busy} onChange={(e) => setSelectedTheme(e.target.value)}>
                  {effectiveThemes.map((id) => (
                    <option key={id} value={id}>
                      {id}
                    </option>
                  ))}
                </select>
              </label>

              <h3>Impact preview</h3>
              {impact.map((report) => {
                const blocked = Boolean(report.error) || report.artifacts.some((a) => a.requires_review);
                const needsPdf = aRequiresPdf(report) && !renderer;
                return (
                  <div key={report.transaction_id} className="pl-card" style={{ marginBottom: 'var(--space-3)' }}>
                    <p style={{ margin: '0 0 8px' }}>
                      <strong>Transaction</strong> <span className="pl-mono">{report.transaction_id}</span>
                    </p>
                    {report.error && <Banner tone="danger">{report.error}</Banner>}
                    {needsPdf && (
                      <Banner tone="danger">
                        This publication includes PDF files, but Typst 0.13.1 was not found. Configure Typst under Settings before applying branding.
                      </Banner>
                    )}
                    {blocked && !report.error && (
                      <Banner tone="warn">
                        Substantive dependency changes or inactive approval detected. Re-approve affected documents before rebuilding; staff files will not be altered.
                      </Banner>
                    )}
                    <ul className="pl-files">
                      {report.artifacts.map((art) => (
                        <li key={`${art.document_id}:${art.output_name}`}>
                          <span className="pl-file-name">{art.output_name}</span>
                          <span className="pl-muted">rev {art.revision}</span>
                          {art.error ? (
                            <span className="pl-problem">{art.error}</span>
                          ) : art.changes.length > 0 ? (
                            <span className="pl-problem">
                              Dependency changed ({art.changes.map((c) => `${c.path}: ${c.kind}`).join(', ')}) — requires new approval
                            </span>
                          ) : (
                            <span>Unchanged dependencies — ready</span>
                          )}
                        </li>
                      ))}
                    </ul>
                  </div>
                );
              })}
            </>
          )}
        </>
      )}

      {!loading && !result && mode === 'batch' && (
        <>
          <p className="pl-muted">
            Publishes approved snapshots across your library together. Draft changes that have not been approved are always excluded.
          </p>

          {impact.length > 1 && (
            <Banner tone="warn">
              Multiple separate legacy publications are currently active. Batch replacement requires a single active publication lineage; use Apply branding or publish individual documents instead.
            </Banner>
          )}

          {impact.some((r) => r.error || r.artifacts.some((a) => a.requires_review)) && (
            <Banner tone="warn">
              Some existing published dependencies have changed since approval. Verify affected documents before replacing staff files.
            </Banner>
          )}

          <div className="pl-form-row">
            <label className="pl-field">
              <span>Output profile</span>
              <select value={selectedProfile} disabled={busy} onChange={(e) => setSelectedProfile(e.target.value)}>
                {profiles.length === 0 ? (
                  <option value="staff">staff (HTML)</option>
                ) : (
                  profiles.map((p) => (
                    <option key={p.name} value={p.name}>
                      {p.name} ({[p.html && 'HTML', p.pdf && 'PDF'].filter(Boolean).join(' + ')})
                    </option>
                  ))
                )}
              </select>
            </label>
            <label className="pl-field">
              <span>Theme</span>
              <select value={selectedTheme} disabled={busy} onChange={(e) => setSelectedTheme(e.target.value)}>
                {effectiveThemes.map((id) => (
                  <option key={id} value={id}>
                    {id}
                  </option>
                ))}
              </select>
            </label>
          </div>

          {batchPdfMissing && (
            <Banner tone="danger">
              The selected profile creates PDF files, but Typst 0.13.1 was not found. Configure Typst under Settings or choose an HTML-only profile.
            </Banner>
          )}

          <h3>Approved documents to include ({eligible.length})</h3>
          {eligible.length === 0 ? (
            <Banner tone="info">No approved or currently published documents are available to rebuild.</Banner>
          ) : (
            <div className="pl-scroll-list">
              {eligible.map((item) => (
                <label key={item.id} className="pl-check" style={{ display: 'flex' }}>
                  <input
                    type="checkbox"
                    checked={item.checked}
                    disabled={busy}
                    onChange={(e) => {
                      const next = e.target.checked;
                      setRemovalPreview(null);
                      setEligible((prev) => prev.map((x) => (x.id === item.id ? { ...x, checked: next } : x)));
                    }}
                  />
                  <span>
                    <strong>{item.title}</strong> ({item.id}) — {item.note}
                  </span>
                </label>
              ))}
            </div>
          )}

          {removalPreview && removalPreview.length > 0 && (
            <Banner tone="warn">
              Unselecting published documents will remove: {removalPreview.map((r) => r.output_name).join(', ')}. Tick the removal authorisation below to proceed.
            </Banner>
          )}

          {impact.length === 1 && (
            <label className="pl-check">
              <input type="checkbox" checked={allowRemoval} disabled={busy} onChange={(e) => setAllowRemoval(e.target.checked)} />
              <span>Authorise removal of any previously published files that are deselected above</span>
            </label>
          )}

          {excluded.length > 0 && (
            <details className="pl-details" open>
              <summary>Excluded documents — drafts never published ({excluded.length})</summary>
              <ul className="pl-diag-list">
                {excluded.map((ex) => (
                  <li key={ex.path}>
                    <strong>{ex.title}</strong> (<span className="pl-mono">{ex.path}</span>): {ex.reason}
                  </li>
                ))}
              </ul>
            </details>
          )}
        </>
      )}
    </Dialog>
  );
}

function aRequiresPdf(report: PublicationImpactReport): boolean {
  return report.artifacts.some((a) => a.output_name.endsWith('.pdf'));
}
