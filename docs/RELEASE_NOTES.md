# Release notes — pre-1.0

PolicyLoop is not tagged 1.0.0 until the gates in [RELEASE_READINESS.md](RELEASE_READINESS.md) and [QUALITY.md](QUALITY.md) pass.

## Current tree (2026-12-03)

- Redesigned desktop interface (`src/app/`): Welcome (with backup restore), Home dashboard, Library, Published, Review dates, tabbed Document editor (Visual + Source, cursor slash menu `/`, toolbar `+ Insert`, **Preview as PDF**, restore-point comparison, autosave and external-change conflict resolution), single-document workflow and Publish preview dialog, blocking interrupted-publishing recovery prompt, and Settings pages (General + Publishing, Branding, Templates & collections, Backup, Import DOCX, Automation and Maintenance recovery).
- Accessibility and responsiveness: skip link to `#main`, `aria-controls` + matching `tabpanel` IDs, `aria-live="polite"` save and publish status, dialog/tab focus restoration and traps, `Ctrl+W`/`Ctrl+N`/`Ctrl+Tab`/`PageUp`/`PageDown` shortcuts, verified colour token contrast (`designTokens.test.ts`), reduced-motion rules and `640×400` 200%-zoom layout support.
- Backend workflow and determinism: `workflow.rs` single-document orchestration, read-only `interrupted_publications` inspection, and deterministic approved PDF compilation via `--creation-timestamp` (ADR-016).
- PDF publishing fixed in the rebuilt app (ADR-017, `docs/pdf-diagnosis-2026-12-03.md`). Typst is now found outside the MSI resource folder too (a chosen location, `POLICYLOOP_TYPST` or Program Files), and every candidate is vetted: pinned `0.13.1`, real file, no symbolic links, outside the workspace. The Publish preview shows **Formats** and the exact reason PDF is missing, with **Choose Typst location…** or **Enable PDF publishing**. **Settings > General > Publishing** shows Typst status and holds both actions. Workspaces first published as web pages only can now add PDFs through a journalled, recoverable profile migration that keeps existing web pages and history unchanged.
- Legacy UI retirement and draft PDF proofing (ADR-018, audit Batch 6): retired `src/legacy/LegacyApp.tsx`, legacy panel/shell components, `src/style.css`, Settings **Show advanced tools** disclosure, and 23 legacy-only Tauri IPC commands. Wired **Preview as PDF** in `DocumentTab` to compile a draft PDF with Typst `0.13.1` into an isolated app-cache/temp preview folder (`policyloop-draft-previews`, never the staff folder) and reveal it in Explorer, surfacing the exact `typst_status` reason when Typst is unavailable. Multi-profile CRUD/fork UI, raw `.typ` source preview, low-level forensic publication inspection, raw-buffer creation/historical-revision selection, and standalone Markdown open are deprecated in the desktop UI (single `staff` profile + **Enable PDF publishing** is the v1 desktop model; core library and CLI support stay intact).
- Packaging & foundation: Phase 0 pins, ADR-009 (`pulldown-cmark` + Typst CLI), ADR-014 (self-hosted Figtree and Source Serif 4), Windows MSI bundling Typst `0.13.1` (online install + GUI launch evidenced; SHA-256 recorded in [RELEASE_READINESS.md](RELEASE_READINESS.md)).

## Known limitations

- Typst is supplied to the release script at build time; binaries are not committed to Git.
- The Typst version check is an identity check on an administrator-chosen executable, not a signature check. UI callers supply the path resolved and vetted by `typst_status` / `bundled_typst`; internal batch IPC parameters (`publication_stage_pdf`, `publication_rebuild`) still accept a caller-supplied path directly at the Rust command signature.
- **Enable PDF publishing** re-renders existing web pages with the workspace's default theme. If an earlier publish used a different theme, those pages update to the default theme appearance. Approved content does not change.
- Installer signing, clean-machine **offline** install proof and running the rebuilt UI inside a Tauri window (UX-08) remain open.
- Real crash/disk-full hardware sims remain external blockers.
- Visual editor preserves paragraphs, headings 1–3, inline emphasis/strong/strike/code, `http(s)`/`mailto` links and tight nested lists; quotes, horizontal rules, loose lists, multi-paragraph list items, Mermaid and advanced tables stay in Source view (see `docs/DECISIONS.md`).
- Inspector "Used in" reverse-reference view for policy documents and automatic listing of existing automation YAML files wait on backend command support (`component_impact` currently covers `components/` and `assets/` only; no `list_automations` command exists).
- Optional Pandoc DOCX import is review-only and not sandboxed by the OS.

## Upgrade / migration

Schema version 1 only. Cross-version migration is intentionally absent. Backup before experimenting; see [BACKUP_RESTORE.md](BACKUP_RESTORE.md).
