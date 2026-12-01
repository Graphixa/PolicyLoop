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
- [ ] P1-02 Workspace schema/init/open/migration; separate output validation and path safety (US-01).
  - [x] Implementation: Explicit schema-1 migration planning boundary and unsupported-version regression cases; no cross-version migration exists. (verification pending).
  - [x] Versioned manifest validation, separate roots, no-clobber initialisation (CI 46262654120).
  - [x] Implementation: recheck private root after exclusive initialisation reservation (b4be99d; verification pending).
  - [x] Reject nonportable Windows device names and invalid filename characters on document paths; verify case-aliased root overlap on Windows.
  - [x] Verify schema 1 reopens without migration and unsupported versions/interrupted initialisation preserve source and output.
  - [x] Verify schema compatibility, root separation, traversal rejection and Windows junction escape rejection; no earlier supported schema requires conversion.
  - [ ] Migration and full path safety acceptance.
- [ ] P1-03 Safe writes, local lock, hash conflict detection, recovery files (US-04/15).
  - [x] Cooperative writer lock, bounded no-clobber creation, staged replacement and stale-hash rejection (CI 46263829594).
  - [x] Recovery records with intended hashes and read-only inspection (CI 46267078246).
  - [x] Implementation: explicit hash-guarded recovery restoration and regression tests (6f7d9f8; verification pending).
  - [x] Implementation: explicit recovery restoration IPC and desktop controls (298ceb8; verification pending).
  - [x] Preview and explicitly restore recovery records with draft/record hash guards, retained history and simulated interrupted-write regression.
  - [x] Kill writer subprocesses before/after replacement and verify lock release, retained recovery records and unchanged publication bytes.
  - [ ] Crash recovery and resolution acceptance tests.
- [x] P1-04 Collections, metadata validation, stable IDs, rebuildable index and watcher (US-02/05).
  - [x] Collection creation and required string validation, duplicate and changed ID rejection (CI 46266577687).
  - [x] SQLite projection rebuild regression and desktop watcher integration compile (CI 46267608267).
  - [x] Implementation: persistent disposable SQLite projection with fresh scan and memory fallback (a6caa65; verification pending).
  - [x] Persist the index in local app cache and verify restart, deleted/corrupt cache recovery and native watcher invalidation.
  - [ ] Persistent cache and runtime watcher acceptance tests.
- [ ] P1-05 Library UI, search, create/rename/move, accessible navigation.
  - [x] Implementation: Move journal enumeration and explicit source-only retry through backend and desktop; duplicate/conflicting files remain untouched. (verification pending).
  - [x] Implementation: Desktop movement routed through journalled move API with generated transaction ID and manual recovery inspection. (verification pending).
  - [x] Implementation: Private move intent records and read-only hash-based interruption inspection; regression cases added. (verification pending).
  - [x] Implementation: Apply conservative reference guard to same-directory moves through move API. (verification pending).
  - [x] Implementation: Conservative cross-directory movement for unlinked libraries, no-clobber creation, stale-hash checks and desktop control; reference migration remains outstanding. (verification pending).
  - [x] Implementation: library search by title, path and ID, creation and guarded same-directory rename with IPC and desktop controls (2802b24; verification pending).
  - [ ] Cross-directory move with reference preservation, rename interruption recovery and accessibility acceptance.
Gate: offline workspace survives restart, external edits and index deletion.

## Phase 2 — authoring (0.2)

- [ ] P2-01 Production format adapter, semantic model and conformance fixtures.
  - [x] Implementation: bounded flat semantic tables with column alignment, Markdown serialisation, HTML column headers and Typst repeating header generation; regression cases added (verification pending).
  - [x] Implementation: flat tight ordered/unordered semantic lists, round-trip regression cases and HTML/Typst generation (verification pending; nested and loose lists outstanding).
  - [x] Implementation: separate rich inline semantic parser for nested emphasis, strong, strike, code, links and breaks; regression tests (4c09cd8; verification pending).
  - [x] Implementation: rich inline Markdown serialisation with semantic equality guard and regression tests (a6dea6e; verification pending).
  - [x] Implementation: recursive TypeScript rich list projection with ordered starts, multi-paragraph items and bounded nesting; regression cases (verification pending; native parity and tight/loose syntax outstanding).
  - [ ] Editor/renderer parity, remaining block structures and production integration.
- [ ] P2-02 Visual/source editor, undo/redo, autosave draft, unsaved-change handling (US-03/04).
  - [x] Implementation: manual conflict reconciliation against inspected external hash, and editor mutation/switching guard during workspace operations (verification pending).
  - [x] Implementation: Opt-in debounced autosave, failed-save pause, external saved version inspection and explicit reload. (verification pending).
  - [x] Implementation: experimental TypeScript rich semantic projection and rejection tests (48bf3d6; verification pending).
  - [x] Implementation: Visual-entry preflight compares eligible source with Tiptap serialisation and rejects normalising transitions; regression fixtures added (verification pending).
  - [x] Implementation: preserve original body bytes on unchanged visual apply, with regression cases (verification pending).
  - [x] Implementation: failed standalone file imports retain the current workspace save target (verification pending).
  - [x] Implementation: preserve uniform CRLF convention on changed visual bodies, with regression case (verification pending).
  - [x] Implementation: disable unsupported visual mark controls and explain current formatting limits (verification pending; rich mark activation outstanding).
  - [x] Implementation: restricted canonical strong/emphasis visual entry and editing with round-trip regression cases (verification pending; nested marks and cross-adapter parity outstanding).
  - [x] Implementation: guarded visual tight-list controls, indent/outdent, transaction-driven toolbar state and original-source revalidation; regression cases added (verification pending; nested list serializer and native parity outstanding).
  - [ ] Rich editor activation, mark normalisation and cross-adapter conformance, autosave and runtime acceptance.
  - [x] Implementation: canonical strikethrough visual editing and regression cases; formatting controls expose pressed state (verification pending).
- [ ] P2-03 Asset import, relative links, table editing and safe paste.
  - [x] Implementation: structured source table builder and imported image insertion with description, bounded dimensions, escaping and regression cases (verification pending; in-place visual editing outstanding).
  - [x] Implementation: Bounded plain-text visual clipboard paste with unsupported syntax rejection. (verification pending).
  - [x] Implementation: reject file-only/rich-only clipboard input and visual drag-and-drop rather than falling through to default editor handlers (verification pending).
  - [x] Implementation: supplied raster bytes in self-contained HTML and Typst generators, signature checks and Base64 regression cases (verification pending).
  - [x] Implementation: captured direct image resolution and approved renderer integration with missing-asset regression case (verification pending).
  - [x] Implementation: nested component image rebasing, combined captured rendering and preliminary PNG/GIF dimension inspection with regression cases (verification pending).
  - [x] Implementation: JPEG header dimension inspection and mandatory header resource limits in asset import, extracted media review, HTML and Typst generation (verification pending).
  - [x] Implementation: aggregate encoded asset count, byte and declared pixel limits in both renderers, offline HTML source regression fixture (verification pending).
  - [ ] Full decoding, animated frame resource limits and offline renderer runtime compatibility.
  - [x] Implementation: rich Markdown image semantics and round-trip regression (d4039f5; verification pending).
  - [x] Implementation: bounded content-addressed raster asset import and deduplication regression (83d518f; verification pending).
  - [x] Implementation: document-relative asset references, IPC and desktop import with copyable Markdown (9ae0671; verification pending).
  - [x] Implementation: source table builder column alignment controls and Markdown alignment regression cases (verification pending).
  - [x] Implementation: source block insertion preserves existing bytes and CRLF convention, with empty-body and separator regression cases (verification pending).
  - [ ] Image decoding/resource validation, table editing and safe paste.
- [ ] P2-04 Alerts, footnotes, directives and image attributes; gate each feature by round-trip tests.
  - [x] Implementation: preliminary GitHub alert kind model, single-paragraph parsing/serialisation, HTML and Typst rendering and round-trip case (verification pending).
  - [x] Implementation: multi-paragraph alert group identity, Markdown serialisation and grouped HTML/Typst containers with boundary regression case (verification pending).
  - [x] Implementation: shared alert accent derivation, theme-linked Note/Tip accents, HTML/Typst container styling and presentation regression case (verification pending).
  - [x] Implementation: semantic footnote definitions and references, label validation, Markdown round-trip case and HTML/Typst endnote rendering (verification pending).
  - [x] Implementation: HTML footnote return navigation for repeated references and additional validation regression cases (verification pending).
  - [x] Implementation: native Typst footnote source generation, repeated-reference labels and source regression case (verification pending).
  - [x] Implementation: restricted nested example/definition directives, boundary limits, semantic round-trip and HTML/Typst containers (verification pending).
  - [x] Implementation: document-wide footnote validation across directive chunks, external definitions and theme-accent container styling (verification pending).
  - [x] Implementation: restricted percentage image width model, parser, serialisation, HTML/Typst sizing and bounds regression cases (verification pending).
  - [x] Implementation: image alignment model, combined width/alignment parsing and serialisation, HTML/Typst alignment and round-trip case (verification pending).
  - [x] Implementation: bounded image captions, percent-encoded caption grammar, HTML/Typst caption rendering, regression cases and experimental format documentation (verification pending).
  - [x] Implementation: pinned image suffix preservation for simple and angle-bracket destinations, component regression case, independently configurable alert accents with inherited theme overrides and shared renderer settings (verification pending).
  - [x] Implementation: titled pinned image destination rewriting with reparse guard and regression case; independently configurable inherited container accents in HTML and Typst (verification pending).
  - [x] Implementation: Typst image title fallback caption and corrected HTML caption placement (verification pending).
  - [ ] Native footnote PDF runtime verification, definitions inside containers, additional image attributes, editor integration and grammar conformance fixtures.
- [ ] P2-05 Shared components, document references, cycle detection and dependency hashes (US-10).
  - [x] Implementation: Stable document ID lookup with duplicate/missing rejection, regression case and desktop navigation. (verification pending).
  - [x] Implementation: recursive pinned text-component expansion and approved rendering integration with regression cases (verification pending; images unsupported).
  - [x] Implementation: Markdown-aware relative image discovery and pinning (c4ce2a3; verification pending).
  - [ ] Document references, editor integration and full conformance.
- [ ] P2-06 Metadata form, validation diagnostics and keyboard/accessibility checks.
  - [x] Implementation: Conservative scalar-string metadata editing form with protected fields, body preservation and explicit YAML normalisation confirmation. (verification pending).
  - [x] Implementation: Saved-document metadata diagnostics desktop panel; editable metadata form remains outstanding. (verification pending).
  - [x] Implementation: structured required-field, unknown collection and duplicate-ID diagnostics with regression case and CLI (verification pending).
  - [x] Implementation: metadata form binds pending edits to the original source and blocks stale application after source changes (verification pending).
  - [x] Implementation: scalar metadata editing alongside preserved non-string fields, protected replacement checks, CRLF and no-op preservation, regression cases (verification pending).
  - [x] Implementation: range-based existing scalar replacement with unrelated YAML byte preservation and regression cases (verification pending).
  - [x] Implementation: field-specific accessible edit labels and input length constraints in metadata controls (verification pending).
  - [x] Implementation: append new metadata fields without rewriting existing block YAML; reject flow mapping insertion and add regression cases (verification pending).
  - [ ] Desktop metadata form and accessibility acceptance.
Gate: supported documents round-trip without semantic loss; unsupported content cannot be silently discarded.

## Phase 3 — governance (0.3)

- [ ] P3-01 Revision state machine and immutable approved snapshots (US-06).
  - [x] Implementation: Desktop candidate capture, digest inspection and explicit final approval controls. (verification pending).
  - [x] Pure lifecycle transition rules and bypass rejection tests (CI 46267078246).
  - [x] Persistent checkpoint-bound review request (CI 46269231694).
  - [x] Append-only return decision regression and status controls compile (CI 46269777561).
  - [x] Implementation: private no-clobber approval candidate capture with checkpoint binding, dependency bytes and regression tests (verification pending).
  - [x] Implementation: explicit no-clobber final approval record and active approved snapshot lookup bound to candidate digest (verification pending).
  - [ ] Complete dependency closure, return-to-draft lifecycle, approval UI and runtime acceptance.
- [ ] P3-02 Revision numbering, change summaries, approval metadata and dependency pinning.
  - [x] Numbered private checkpoints, summaries, hash verification and prior source preservation (CI 46268041689).
  - [x] Explicit dependency byte/hash snapshot helper (CI 46269777561).
  - [x] Prototype recursive component discovery and cycle detection (CI 46270273171).
  - [x] Markdown-aware code exclusion regression (CI 46271102375).
  - [x] Implementation: recursive component and image dependency snapshot with deterministic ordering and regression tests (verification pending).
  - [x] Implementation: approval actor/time and source/candidate hash binding; discovered dependency change gate (verification pending).
  - [x] Implementation: final approval regression cases for identity, digest, duplicate approval, draft edits and withdrawal (verification pending).
  - [ ] Complete dependency closure validation and runtime acceptance.
- [ ] P3-03 History/diff, restore as draft, supersede and withdrawal (US-11).
  - [x] Implementation: Desktop candidate withdrawal and supersession controls with confirmation. (verification pending).
  - [x] Private history browser compiles (CI 46268041689).
  - [x] Guarded checkpoint restoration and stale-hash rejection (CI 46268623844).
  - [x] Side-by-side comparison compiles (CI 46269777561).
  - [x] Bounded positional line comparison (CI 46271102375).
  - [x] Desktop changed-line view compiles (CI 46272911918).
  - [x] Implementation: bounded locally aligned comparison (9dd8dd7; verification pending).
  - [x] Implementation: append-only candidate withdrawal and forward-only supersession records (verification pending).
  - [ ] Runtime comparison acceptance, authorised revision supersession and withdrawal, lifecycle integration.
- [ ] P3-04 Review dashboard and CSV register (US-12).
  - [x] Implementation: Published review dashboard and reminder controls. (verification pending).
  - [x] Private basic CSV register and IPC (CI 46271102375).
  - [x] Desktop register preview/download compiles (CI 46272911918).
  - [x] Implementation: working-document review-date dashboard and IPC (24145de; verification pending).
  - [x] Implementation: current committed revision review dashboard from captured approved metadata (verification pending).
  - [ ] Runtime WebView download acceptance and published dashboard UI.
Gate: draft never replaces published revision; approved snapshot remains unchanged.

## Phase 4 — publishing and design (0.5)

- [ ] P4-01 Production Typst and HTML renderers, offline fonts/assets, sanitisation.
  - [x] Implementation: trusted local Typst executable invocation, temporary compilation root, timeout and bounded PDF output (verification pending).
  - [ ] Bundled executable identity, process isolation, font packaging and PDF provenance/runtime tests.
  - [x] Implementation: render active approved snapshots without reading working drafts; reject unsupported pinned dependencies (verification pending).
  - [x] Implementation: restricted semantic HTML renderer with escaping, link validation, CSP and regression tests (3d430e8; verification pending).
  - [x] Implementation: restricted semantic-to-Typst source generator with literal escaping and regression tests (549b05e; verification pending).
  - [ ] Verified asset resolution, theme integration, remaining block types, renderer execution and PDF acceptance.
- [ ] P4-02 Theme schema, inheritance, visual token editor and actual PDF preview (US-07/09).
  - [x] Implementation: Basic visual brand, accent and typography controls with sample preview and explicit YAML application. (verification pending).
  - [x] Implementation: Compiled private draft PDF download control using explicit trusted local Typst executable. (verification pending).
  - [x] Implementation: Desktop YAML theme creation, digest-guarded replacement and saved draft source preview. (verification pending).
  - [x] Implementation: validated theme token schema and bounded inheritance with cycle detection and tests (506f68b; verification pending).
  - [x] Implementation: workspace theme creation and retrieval with inheritance validation and tests (e3879bf; verification pending).
  - [x] Implementation: shared renderer presentation settings and cross-renderer regression tests (verification pending).
  - [x] Implementation: persisted workspace theme resolution wired to private HTML and Typst source previews with regression test (9547c22; verification pending).
  - [x] Implementation: inherited per-kind box background, border and padding tokens with validation and both renderer integrations (verification pending).
  - [x] Implementation: guarded theme replacement with descendant validation, private compiled draft PDF preview and CLI theme listing (verification pending).
  - [ ] Desktop preview controls, visual token editor, contrast validation and compiled PDF runtime acceptance.
- [ ] P4-03 Policy/procedure/guideline templates and collection defaults.
  - [x] Implementation: Load and replace existing custom templates with exact-byte digest guard and desktop confirmation. (verification pending).
  - [x] Implementation: Desktop custom template enumeration, selection and guarded default clearing. (verification pending).
  - [x] Implementation: Backend custom template enumeration and expected-value guarded clearing of custom defaults. (verification pending).
  - [x] Implementation: Guarded custom collection defaults, built-in fallback, automatic draft selection and desktop controls. (verification pending).
  - [x] Implementation: Desktop custom template registration and managed draft creation. (verification pending).
  - [x] Implementation: built-in draft skeletons with YAML metadata serialisation and regression tests (7debab0; verification pending).
  - [x] Implementation: managed template draft creation with additional metadata and collection validation (verification pending).
  - [x] Implementation: optional persistent collection template defaults and regression tests (f5e0582; verification pending).
  - [x] Implementation: expected-value guarded default editing and automatic template selection with CLI creation (verification pending).
  - [x] Implementation: custom template schema, private persistence, explicit managed draft creation and CLI (verification pending).
  - [ ] Desktop integration, custom default selection and persistence regression tests.
- [ ] P4-04 Publication staging, journal, manifest, archives and failure recovery (US-07/15).
  - [x] Implementation: Current-lineage gate for replacement and missing-artifact restoration, plus competing pending replacement exclusion (verification pending).
  - [x] Implementation: Explicit approved revision selection plan generation and desktop staging, sealing, archive, readiness, first-time commit/resume, replacement and missing artifact recovery controls. (verification pending).
  - [x] Implementation: versioned manifest and pure journal transition model with regression tests (verification pending).
  - [x] Implementation: private prepared journal persistence and no-clobber regression (f3b41f3; verification pending).
  - [x] Implementation: private artifact staging, manifest hash checks and staged journal marker (1b7fc49; verification pending).
  - [x] Implementation: read-only interrupted stage inspection and artifact integrity classification (verification pending).
  - [x] Implementation: persistent private abort records, closed-stage guards and verified sealed-stage archive creation (verification pending).
  - [x] Implementation: publication plan approval identity and output profile validation (verification pending).
  - [x] Implementation: archive integrity inspection and approved-source HTML staging entry point (verification pending).
  - [x] Implementation: HTML provenance records, deterministic approved-source re-render verification and private readiness marker requiring verified archive (verification pending).
  - [x] Implementation: first-time HTML staff commit with readiness revalidation, no-clobber distribution, durable reservation/completion records and read-only staff artifact inspection (verification pending).
  - [x] Implementation: explicit first-time publication resume with conflict rejection and final staff hash verification (verification pending).
  - [x] Implementation: private approved PDF staging with source, candidate, generated Typst and executable digest provenance (verification pending).
  - [x] Implementation: mandatory exact PDF rebuild verification with explicit renderer, combined HTML/PDF readiness, first-time commit and resume (verification pending).
  - [x] Implementation: historical committed archive validation and read-only replacement preflight (verification pending).
  - [x] Implementation: persistent replacement reservation, two-generation staff inspection and no-clobber restoration of missing still-approved committed artifacts (verification pending).
  - [x] Implementation: resumable replacement execution with previous hash checks, archived prior bytes and committed record (verification pending; requires exclusive external access).
  - [ ] Non-cooperating writer race mitigation, superseded archive restoration policy, PDF determinism and failure injection tests.
- [ ] P4-05 Dependency impact analysis, batch rebuild, substantive-change approval gate (US-09/10).
  - [x] Implementation: Desktop current dependency impact inspection, presentation rebuild preparation and replacement preflight. (verification pending).
  - [x] Implementation: deterministic dependency snapshot comparison and change classification with regression tests (verification pending).
  - [x] Implementation: working-library dependency impact scan with explicit unresolved-document diagnostics (verification pending).
  - [x] Implementation: committed-publication dependency comparison, presentation rebuild validation gate and private HTML rebuild planning (verification pending).
  - [x] Implementation: workspace-wide committed publication enumeration, mixed HTML/PDF rebuild planning and same-revision replacement dependency gate (verification pending).
  - [x] Implementation: committed replacement lineage selection, cycle/overlap rejection and current impact report (verification pending).
  - [ ] Full dependency closure validation and runtime acceptance.
- [ ] P4-06 Output profiles, stable names, collision checks, staff folder setup guide (US-08/17).
  - [x] Implementation: Desktop output profile creation, lookup and unused-profile replacement. (verification pending).
  - [x] Implementation: portable output filename validation and case-insensitive collision checks (2aa5fdf; verification pending).
  - [x] Implementation: output profile model and stable ID-derived filename generation with regression tests (verification pending).
  - [x] Implementation: private output profile persistence and case collision regression (verification pending).
  - [x] Implementation: guarded unused profile editing and preliminary staff setup guidance (verification pending).
  - [ ] Existing profile migration, desktop configuration and setup acceptance.
Gate: approved-only batch rebrand; archived bytes unchanged; failure injection passes.

## Phase 5 — automation and migration (0.8)

- [ ] P5-01 CLI workspace validate, build, publish, register, backup and restore (US-16).
  - [x] Implementation: CLI replacement reservation, execution/resumption, inspection and missing archive artifact restoration (verification pending).
  - [x] Implementation: renderer-aware publication readiness, commit, resume and replacement preflight CLI (verification pending).
  - [x] Implementation: CLI approved PDF compilation and standalone review-only DOCX conversion (verification pending).
  - [x] Implementation: CLI first-time HTML publication commit, resume and staff inspection (verification pending).
  - [x] Implementation: native CLI dispatch, managed metadata validation and CSV register with regression tests (3353060; verification pending).
  - [x] Implementation: CLI backup, verify-backup and restore commands with round-trip regression (6c256d2; verification pending).
  - [x] Implementation: CLI draft HTML/Typst source preview (verification pending).
  - [x] Implementation: CLI draft PDF compilation, theme listing, collection default lookup and creation, publication impact report (verification pending).
  - [ ] Compiled PDF build, approved publication and CLI acceptance.
- [ ] P5-02 Declarative triggers/actions, dry run, idempotency, logs and bounded retries (US-13).
  - [x] Implementation: Desktop automation creation, dry run, execution and attempt inspection. (verification pending).
  - [x] Implementation: bounded declarative trigger/action schema and pure dry-run planner with regression tests (verification pending).
  - [x] Implementation: private automation configuration creation and retrieval (f2f0f79; verification pending).
  - [x] Implementation: durable attempt reservations, result records, successful-run deduplication and bounded retries with regression tests (verification pending).
  - [x] Implementation: built-in private report dispatch, configuration hash binding, date-specific run identity and no-clobber report reuse with regression test (verification pending).
  - [x] Implementation: CLI automation planning/execution and read-only attempt inspection (verification pending).
  - [x] Implementation: CLI automation attempt inspection (verification pending).
  - [ ] Desktop dispatch, full per-action idempotency, inspection regression tests and runtime acceptance.
- [ ] P5-03 Review reminders and documented OS scheduling; no always-on claims.
  - [x] Implementation: working-document reminder report, CLI command and Windows scheduling documentation (verification pending).
  - [x] Implementation: published revision reminders and CLI (verification pending).
  - [ ] Regression tests and scheduled execution acceptance.
- [ ] P5-04 Optional Pandoc DOCX import, asset extraction and conversion review (US-14).
  - [x] Implementation: Session-held digest-bound DOCX conversion review, Markdown/warning/media listing and explicit managed draft acceptance. (verification pending).
  - [x] Implementation: optional trusted local Pandoc execution on temporary DOCX copy, bounded Markdown output and review-only result (verification pending).
  - [x] Implementation: fixed converter argument planning and bounded conversion review with original hash and regression tests (verification pending).
  - [x] Implementation: Pandoc media extraction request, bounded extracted media review and Markdown image reference validation (verification pending).
  - [x] Implementation: digest-bound media acceptance, content-addressed storage and restricted inline image destination rewriting (verification pending).
  - [x] Implementation: explicit managed draft acceptance with separate collection metadata, digest validation and regression cases (verification pending).
  - [ ] OS sandboxed execution, DOCX structure validation, decoded image validation, broader image syntax, desktop import review and runtime tests.
- [ ] P5-05 Portable export and backup/restore verification (US-15/17).
  - [x] Implementation: Desktop backup export, verification and closed-session restoration controls. (verification pending).
  - [x] Implementation: bounded backup manifest, streaming integrity verification and new-directory export (verification pending).
  - [x] Implementation: bounded manifest loading, complete file inventory verification and new-root restoration with round-trip regression (verification pending).
  - [x] Implementation: CLI backup/restore workflow and administrator documentation (verification pending).
  - [ ] Interrupted export handling, runtime recovery journal coverage and round-trip acceptance.
Gate: end-to-end migration and automation using synthetic documents.

## Phase 6 — release candidate to 1.0

- [ ] P6-01 Windows installer, bundled renderer, clean-machine offline test (US-18).
  - [x] Implementation: opt-in Windows MSI configuration with offline WebView2 installer, pinned-toolchain/lockfile preflight and SHA-256 sidecar script (verification pending; renderer bundling and signing outstanding).
- [ ] P6-02 Security/path traversal, malformed input, resource limits and dependency licence audit.
  - [x] Implementation: converter canonical directory and absent-output preflight, unsafe output type rejection during execution, preservation regression cases (verification pending).
  - [x] Implementation: Portable document path component validation including Windows reserved device names and regression cases. (verification pending).
- [ ] P6-03 Crash recovery, disk-full, read-only output, sync-conflict simulations.
  - [x] Implementation: Synthetic two-artifact interrupted publication and conflict-safe resume regression (verification pending).
  - [x] Implementation: atomic no-clobber publication reservation, private per-artifact interruption hooks, final staff hash verification and recovery classification regression (verification pending; full interrupted publication test outstanding).
  - [x] Implementation: private save failure checkpoints and regression cases for recovery preservation and external edits after staging (verification pending; real process termination and disk-full tests outstanding).
  - [x] Implementation: Regression cases for destination collision and oversized replacement preserving original bytes. (verification pending).
- [ ] P6-04 Accessibility, performance baseline with 250 synthetic documents, fix critical regressions.
  - [x] Implementation: 250-document synthetic scan/lookup measurement harness, keyboard skip navigation, visible focus and reduced-motion styling. (verification pending).
- [ ] P6-05 User guide, admin setup, backup/restore, format reference, troubleshooting and release notes.
  - [x] Implementation: Quality guide instructions for synthetic performance, resilience and accessibility acceptance. (verification pending).
  - [x] Implementation: Release readiness and troubleshooting guide (docs/RELEASE_READINESS.md). (verification pending).
  - [x] Implementation: Preliminary desktop workflow documentation (docs/DESKTOP_WORKFLOW.md). (verification pending).
  - [x] Implementation: preliminary theme, template, output profile and CLI configuration guide (docs/CONFIGURATION.md).
  - [ ] Complete user guide, troubleshooting and release notes.
- [ ] P6-06 Execute every user story and quality gate; maintainer accepts scope exceptions explicitly.
  - [x] Implementation: Extended synthetic publication acceptance scenario for presentation replacement, competing reservations and historical restoration rejection (verification pending).
  - [x] Implementation: Synthetic checkpoint/review/approval/draft divergence/HTML publication/recovery acceptance scenario and documented invocation (verification pending).
- [ ] P6-07 Tag 1.0.0, publish verified installer/checksum and migration notes.
Gate: all mandatory acceptance tests pass; no unresolved critical data-loss/security defects.

## Post-1.0

CrabMark adapter and migration, advanced tables/diagrams if deferred, additional platforms, richer workflow builder, optional cloud API, staff acknowledgements and DOCX export. No multi-user commitment.

- [x] Implementation batch: native tight-list nesting metadata, parser, serialiser and HTML/Typst adapters; regression fixture added. Compilation, renderer execution and frontend parity pending.

- [x] Implementation: shared native/frontend tight-list projection corpus covering mixed list types, non-default numbering and multiple depths. Executable conformance remains pending.

- [x] Implementation: reusable component reference source insertion, path validation and guarded unique-reference replacement helper with regression cases. Target picker and integrated replacement UI remain outstanding; verification deferred.

- [x] Implementation: workspace component discovery, target validation, saved-document impact inspection and guarded working-source replacement controls. Runtime and platform path-safety acceptance pending.

- [x] Implementation: canonical plain-table loading and replacement, image width/alignment/caption authoring, standalone image replacement and source preservation fixtures. Rich-cell editing and runtime acceptance remain outstanding.

- [x] Implementation: read-only move preflight with source hash, destination collision and per-document reference blockers; desktop preflight and execution recheck; synthetic regression fixture. Linked-document migration and relative asset rewriting remain outstanding.

- [x] Implementation: linked-move read-only rewrite plan with original/proposed bytes, expected hashes, relative destination recalculation and explicit unsupported-syntax blockers. Corrected absent-destination preflight validation. Transactional application and recovery remain outstanding.

- [x] Implementation: private linked migration reservation, plan digest and stale-plan revalidation, no-clobber destination creation, guarded reference application and interrupted-state inspection. Explicit resume/rollback, journal enumeration, preview UX and fault-injection acceptance remain outstanding.

- [x] Implementation: linked migration journal enumeration, unified preview/digest, untouched reservation retry, conflict-guarded restoration of original documents retaining destination, desktop recovery controls and synthetic recovery fixture. Partial forward resume, destination ownership proof, explicit duplicate reconciliation and fault-injection acceptance remain outstanding.

- [x] Implementation: synced immutable migration phase markers bound to journal digest, progress inspection, reconciliation acknowledgement requiring consistent current endpoints, desktop controls and synthetic fixture. Markers are historical evidence, not ownership proof; partial forward resume and safe duplicate deletion remain outstanding. Directory durability and fault injection pending.

- [x] Implementation: Windows renderer resource staging with explicit checksum/version inputs, bundled executable discovery and selection, bounded converter diagnostics and PDF envelope validation. Actual binary acquisition, pinned release manifest, offline enforcement, cancellation and installer acceptance remain outstanding.

- [x] Implementation: guarded rollback of uncommitted publication replacements from verified previous archives, expected next-generation hash checks, final previous-generation verification and abort protection against partially changed staff output. Missing replacement artifacts, obsolete output reconciliation, per-artifact durable progress and fault-injection acceptance remain outstanding.

- [x] Implementation: append-only replacement artifact events validated against reserved manifests, explicit missing-artifact restoration to either verified generation without clobbering, and desktop inspection/recovery controls. Event records are historical, not authoritative current state; crash gaps, obsolete artifact reconciliation, dashboard and fault-injection acceptance remain outstanding.

- [x] Implementation: read-only publication manifest difference classification (added, removed, unchanged, changed, identity conflict, downgrade), case-insensitive filename collision handling, desktop preview and synthetic fixture. Changed-set execution, archival removal authorisation and interrupted reconciliation remain outstanding; identical-set replacement restriction retained.

- [x] Implementation: changed-set preflight verifies both archives, proposed rendering provenance, previous staff hashes, workspace roots and absent addition destinations. Changed-set reservation, execution and removal authorisation remain outstanding.

- [x] Implementation: immutable private changed-set reservation with removal authorisation flag, manifest binding, union staff hash inspection, unchanged-state cancellation and desktop controls. Execution and cross-transaction exclusion remain outstanding; no staff writes enabled.

- [x] Implementation: changed-set forward/resume and rollback, no-clobber additions/restoration, archive-verified hash-guarded removals, lineage integration, same-predecessor reservation exclusion and abort guards. Cross-profile collision acceptance, directory durability, external race protection and fault-injection verification remain outstanding.

- [x] Implementation: automation per-action completion markers bound to configuration and run identity, interrupted backup export marker and atomic manifest publication, read-only backup classification, bounded DOCX ZIP central-directory preflight. Runtime verification pending; full DOCX XML/decompression validation, decoded image validation, profile migration and remaining phase items outstanding.

- [x] Implementation: profile listing and non-destructive successor configuration, desktop profile selection, date-correct automation attempt inspection and retry, published reminder reports, image dimension revalidation and angle-bracket image destinations, desktop backup inspection and complete-export reconciliation. Existing staff profile migration, migration recovery, full image decoding, incomplete payload resume and restore journal coverage remain outstanding.

- [x] Implementation: successor profile migration preparation using the previous approved revision selection, format completeness and source hash validation, current-profile and filename overlap checks, changed-set reservation/inspection/forward/rollback reuse, and desktop preparation control. Compilation and migration recovery acceptance pending; concurrent external filesystem access remains unsupported.

- [x] Implementation: DOCX local/central header consistency and overlapping payload rejection, PNG chunk CRC and ending validation, JPEG/GIF completeness checks, and read-only interrupted restore inventory. Full decompression/XML and raster decoding, broader image syntax and backup payload resumption remain outstanding.

- [x] Implementation: source-bound interrupted backup payload resumption with no-clobber atomic file copies and matching-byte checks, desktop export resumption and restore inspection, canonical titled inline image destination rewriting. Full DOCX decompression/XML, full raster decoding, reference-style images and complete restore journal remain outstanding; export resumption uses current source bytes, not a frozen snapshot.
