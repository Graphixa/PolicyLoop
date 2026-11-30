# Roadmap to 1.0

Parent tasks remain unchecked until every acceptance criterion is verified. Verified implementation subtasks are tracked below. IDs are stable. Complete phases in order unless dependency evidence permits parallel work. Each checkbox requires tests and acceptance evidence in the PR. No calendar estimates until phase 0.

## Phase 0 — feasibility (gate before product scaffolding)

- [x] P0-01 Pin Rust/Node/package manager and inspect licence compatibility; document exact setup.
  - [x] Capture npm and Cargo lockfiles from green CI and verify locked frontend and Rust tests locally on Windows.
  - [x] Locked workflow passed on Linux and Windows (CI 46332452366).
  - [x] Inspect the Typst 0.13.1 Windows archive and its embedded font licence notices.
  - [x] Inspect locked Windows and Linux spike dependency licences and record release distribution obligations.
- [x] P0-02 Build minimal Tauri/React/Tiptap spike; load/save Markdown; test US-03/04 baseline.
  - [x] Visual apply preserves plain-text paste and rejects unsupported rich formatting in the editor regression (CI 46332893316).
  - [x] Windows WebView2 loaded, edited, saved and reopened synthetic Markdown in visual and source modes.
  - [x] Windows WebView2 rejected a stale save, preserving the external file and unsaved editor buffer.
- [x] P0-03 Compare Rust parser candidates against editor fixtures; select adapter and headless path; record ADR.
- [x] P0-04 Render semantic tree through Typst; prove A4 pagination, repeating headers/footers, tables, fonts, logo and page numbering; compare direct JSON vs generated Typst.
- [x] P0-05 Prove theme change rebuilds two documents without changing source; test offline renderer distribution.
  - [x] Two PDF builds change after theme edit while Markdown hashes remain unchanged (CI 46261075641).
  - [x] Copied Typst CLI rendered with empty package directories on Windows and with network isolation on Linux (CI 46334628421 format job).
- [x] P0-06 Document supported nodes, known losses and mitigation; fail gate if silent loss or paid dependency required.
  - [x] Document the verified subset and reproduce loss of GFM bare-autolink semantics in the native spike.
  - [x] Reject possible bare GFM autolinks in the native adapter and keep them in source mode in the editor.
  - [x] Verify shared rejection fixtures in both adapters and confirm the native CLI emits no render input for them.
  - [x] Verify bold and italic round trips through the editor, native semantic adapter and PDF spike.
  - [x] Verify nested bullets across the editor, native adapter and PDF, and preserve non-default numbering in native output.
  - [x] Verify GFM double-tilde strikethrough across the editor, native adapter and PDF.
  - [x] Verify inline code across the editor, native adapter and PDF.
  - [x] Verify fenced code blocks across the editor, native adapter and PDF.
  - [x] Preserve custom ordered-list starts and nested indentation across editor saves.
  - [x] Verify checked and unchecked task items across the editor, native adapter and PDF.
  - [x] Render Markdown tables through the native adapter and reject rows that would lose data.
  - [x] Verify visual table insertion and aligned Markdown table round trips.
  - [x] Verify relative document links across the editor, native adapter and PDF annotations.
  - [x] Verify native standalone image references and local PDF rendering.
  - [x] Verify standalone image references survive visual editor saves.
  - [x] Verify the complete mixed PDF fixture across both adapters and visual save/reopen, including soft line breaks.
  - [x] Reject NUL characters before parsing prose or fenced code, preserving source mode.
  - [x] Detect unsupported spike semantics before renderer handoff; automated CLI rejection emits no partial JSON. Production expansion remains P2-01.
Gate: executable spike, fixture results, actual PDFs, decision records and reproducible setup.

## Phase 1 — foundation (0.1)

- [x] P1-01 Scaffold selected architecture, CI, lint/test scripts and typed IPC.
  - [x] Enforce Rust formatting, warning-free Clippy and strict frontend type/unused-code checks in CI.
  - [x] Centralise all 19 IPC command argument/result contracts and compile-check every UI caller, including negative type regressions.
  - [x] Verify new CI gates on Linux and Windows (CI 46341626006).
- [x] P1-02 Workspace schema/init/open/migration; separate output validation and path safety (US-01).
  - [x] Versioned manifest validation, separate roots, no-clobber initialisation (CI 46262654120).
  - [x] Reject nonportable Windows device names and invalid filename characters on document paths; verify case-aliased root overlap on Windows.
  - [x] Verify schema 1 reopens without migration and unsupported versions/interrupted initialisation preserve source and output.
  - [x] Verify schema compatibility, root separation, traversal rejection and Windows junction escape rejection; no earlier supported schema requires conversion.
- [ ] P1-03 Safe writes, local lock, hash conflict detection, recovery files (US-04/15).
  - [x] Cooperative writer lock, bounded no-clobber creation, staged replacement and stale-hash rejection (CI 46263829594).
  - [x] Recovery records with intended hashes and read-only inspection (CI 46267078246).
  - [x] Preview and explicitly restore recovery records with draft/record hash guards, retained history and simulated interrupted-write regression.
  - [x] Kill writer subprocesses before/after replacement and verify lock release, retained recovery records and unchanged publication bytes.
  - [ ] Crash recovery and resolution acceptance tests.
- [x] P1-04 Collections, metadata validation, stable IDs, rebuildable index and watcher (US-02/05).
  - [x] Collection creation and required string validation, duplicate and changed ID rejection (CI 46266577687).
  - [x] SQLite projection rebuild regression and desktop watcher integration compile (CI 46267608267).
  - [x] Persist the index in local app cache and verify restart, deleted/corrupt cache recovery and native watcher invalidation.
- [ ] P1-05 Library UI, search, create/rename/move, accessible navigation.
Gate: offline workspace survives restart, external edits and index deletion.

## Phase 2 — authoring (0.2)

- [ ] P2-01 Production format adapter, semantic model and conformance fixtures.
- [ ] P2-02 Visual/source editor, undo/redo, autosave draft, unsaved-change handling (US-03/04).
- [ ] P2-03 Asset import, relative links, table editing and safe paste.
- [ ] P2-04 Alerts, footnotes, directives and image attributes; gate each feature by round-trip tests.
- [ ] P2-05 Shared components, document references, cycle detection and dependency hashes (US-10).
- [ ] P2-06 Metadata form, validation diagnostics and keyboard/accessibility checks.
Gate: supported documents round-trip without semantic loss; unsupported content cannot be silently discarded.

## Phase 3 — governance (0.3)

- [ ] P3-01 Revision state machine and immutable approved snapshots (US-06).
  - [x] Pure lifecycle transition rules and bypass rejection tests (CI 46267078246).
  - [x] Persistent checkpoint-bound review request (CI 46269231694).
  - [x] Append-only return decision regression and status controls compile (CI 46269777561).
  - [ ] Approval with pinned dependencies, return to draft and immutable approved snapshots.
- [ ] P3-02 Revision numbering, change summaries, approval metadata and dependency pinning.
  - [x] Numbered private checkpoints, summaries, hash verification and prior source preservation (CI 46268041689).
  - [x] Explicit dependency byte/hash snapshot helper (CI 46269777561).
  - [x] Prototype recursive component discovery and cycle detection (CI 46270273171).
  - [x] Markdown-aware code exclusion regression (CI 46271102375).
  - [ ] Asset discovery, complete dependency closure and approval metadata.
- [ ] P3-03 History/diff, restore as draft, supersede and withdrawal (US-11).
  - [x] Private history browser compiles (CI 46268041689).
  - [x] Guarded checkpoint restoration and stale-hash rejection (CI 46268623844).
  - [x] Side-by-side comparison compiles (CI 46269777561).
  - [x] Bounded positional line comparison (CI 46271102375).
  - [x] Desktop changed-line view compiles (CI 46272911918).
  - [ ] Runtime comparison acceptance, aligned diff, supersede and withdrawal.
- [ ] P3-04 Review dashboard and CSV register (US-12).
  - [x] Private basic CSV register and IPC (CI 46271102375).
  - [x] Desktop register preview/download compiles (CI 46272911918).
  - [ ] Runtime WebView download acceptance, review dates and dashboard.
Gate: draft never replaces published revision; approved snapshot remains unchanged.

## Phase 4 — publishing and design (0.5)

- [ ] P4-01 Production Typst and HTML renderers, offline fonts/assets, sanitisation.
- [ ] P4-02 Theme schema, inheritance, visual token editor and actual PDF preview (US-07/09).
- [ ] P4-03 Policy/procedure/guideline templates and collection defaults.
- [ ] P4-04 Publication staging, journal, manifest, archives and failure recovery (US-07/15).
- [ ] P4-05 Dependency impact analysis, batch rebuild, substantive-change approval gate (US-09/10).
- [ ] P4-06 Output profiles, stable names, collision checks, staff folder setup guide (US-08/17).
Gate: approved-only batch rebrand; archived bytes unchanged; failure injection passes.

## Phase 5 — automation and migration (0.8)

- [ ] P5-01 CLI workspace validate, build, publish, register, backup and restore (US-16).
- [ ] P5-02 Declarative triggers/actions, dry run, idempotency, logs and bounded retries (US-13).
- [ ] P5-03 Review reminders and documented OS scheduling; no always-on claims.
- [ ] P5-04 Optional Pandoc DOCX import, asset extraction and conversion review (US-14).
- [ ] P5-05 Portable export and backup/restore verification (US-15/17).
Gate: end-to-end migration and automation using synthetic documents.

## Phase 6 — release candidate to 1.0

- [ ] P6-01 Windows installer, bundled renderer, clean-machine offline test (US-18).
- [ ] P6-02 Security/path traversal, malformed input, resource limits and dependency licence audit.
- [ ] P6-03 Crash recovery, disk-full, read-only output, sync-conflict simulations.
- [ ] P6-04 Accessibility, performance baseline with 250 synthetic documents, fix critical regressions.
- [ ] P6-05 User guide, admin setup, backup/restore, format reference, troubleshooting and release notes.
- [ ] P6-06 Execute every user story and quality gate; maintainer accepts scope exceptions explicitly.
- [ ] P6-07 Tag 1.0.0, publish verified installer/checksum and migration notes.
Gate: all mandatory acceptance tests pass; no unresolved critical data-loss/security defects.

## Post-1.0

CrabMark adapter and migration, advanced tables/diagrams if deferred, additional platforms, richer workflow builder, optional cloud API, staff acknowledgements and DOCX export. No multi-user commitment.
