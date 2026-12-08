<!-- Historical snapshot from main 75e532f. Old next-action instructions and links are historical evidence only. -->

# Roadmap to 1.0

Parent tasks remain unchecked until every acceptance criterion is verified. Verified implementation subtasks are tracked below. IDs are stable. Complete phases in order unless dependency evidence permits parallel work. Each checkbox requires tests and acceptance evidence in the PR. No calendar estimates until phase 0.

## Phase 0 — feasibility (gate before product scaffolding)

- [ ] P0-01 Pin Rust/Node/package manager and inspect licence compatibility; document exact setup.
  - [x] Implementation: pins in SETUP.md / `.nvmrc` 26.14.0 / engines npm 12.2.3 / Rust 1.94.0 (upgraded from 1.92.0 for `tauri-plugin-dialog` 2.9.0, 2026-12-02); `scripts/licence-inventory.mjs` → docs/LICENCES.md (local 2026-12-01; human GPL review still required for gate).
- [ ] P0-02 Build minimal Tauri/React/Tiptap spike; load/save Markdown; test US-03/04 baseline.
  - [x] Implementation: production editor/IPC supersedes spike; `npm test` 96 passed (local 2026-12-01). Native window acceptance outstanding.
- [ ] P0-03 Compare Rust parser candidates against editor fixtures; select adapter and headless path; record ADR.
  - [x] ADR-009 accepted: pulldown-cmark + Typst CLI (docs/DECISIONS.md, 2026-12-01).
- [ ] P0-04 Render semantic tree through Typst; prove A4 pagination, repeating headers/footers, tables, fonts, logo and page numbering; compare direct JSON vs generated Typst.
- [ ] P0-05 Prove theme change rebuilds two documents without changing source; test offline renderer distribution.
  - [x] Two PDF builds change after theme edit while Markdown hashes remain unchanged (CI 46261075641).
  - [x] Implementation: offline distribution procedure via `scripts/build-windows-release.ps1` + `bundled_typst` (binary not committed).
  - [x] Evidence (2026-12-01): Typst 0.13.1 staged into MSI; after online install, `C:\Program Files\PolicyLoop\renderer\typst.exe` runs (`typst 0.13.1`) with upstream `LICENSE` present; desktop GUI launched. Clean-machine **offline** install still outstanding.
- [ ] P0-06 Document supported nodes, known losses and mitigation; fail gate if silent loss or paid dependency required.
  - [x] Implementation: conformance/loss matrix in DOCUMENT_FORMAT.md (2026-12-01); fixture breadth / visual PDF acceptance outstanding.
Gate: executable spike, fixture results, actual PDFs, decision records and reproducible setup.

## Phase 1 — foundation (0.1)

- [ ] P1-01 Scaffold selected architecture, CI, lint/test scripts and typed IPC.
- [ ] P1-02 Workspace schema/init/open/migration; separate output validation and path safety (US-01).
  - [x] Implementation: Versioned manifest validation, separate roots, no-clobber initialisation and recheck after exclusive reservation (CI 46262654120, b4be99d; `validates_schema_and_name` tests schema 0 and 2 fail-closed; speculative `plan_migration` stub retired 2026-12-03).
  - [ ] Migration and full path safety acceptance.
- [ ] P1-03 Safe writes, local lock, hash conflict detection, recovery files (US-04/15).
  - [x] Cooperative writer lock, bounded no-clobber creation, staged replacement and stale-hash rejection (CI 46263829594).
  - [x] Recovery records with intended hashes and read-only inspection (CI 46267078246).
  - [x] Implementation: explicit hash-guarded recovery restoration and regression tests (6f7d9f8; verification pending).
  - [x] Implementation: explicit recovery restoration IPC and desktop controls (298ceb8; verification pending).
  - [ ] Crash recovery and resolution acceptance tests.
- [ ] P1-04 Collections, metadata validation, stable IDs, rebuildable index and watcher (US-02/05).
  - [x] Collection creation and required string validation, duplicate and changed ID rejection (CI 46266577687).
  - [x] Implementation: direct filesystem library scans and stable-ID lookup (`library_baseline` 250 synthetic docs: scan=218.74ms, lookup=152.80ms); unused SQLite cache (`index.rs`/`rusqlite`) and `notify` watcher (`monitor.rs`) retired 2026-12-03 (`crates/core` 98 passed, `src-tauri` 5 passed).
  - [ ] Optional scale index if libraries exceed direct-scan latency budgets.
- [ ] P1-05 Library UI, search, create/rename/move, accessible navigation.
  - [x] Implementation: Move journal enumeration and explicit source-only retry through backend and desktop; duplicate/conflicting files remain untouched. (verification pending).
  - [x] Implementation: Desktop movement routed through journalled move API with generated transaction ID and manual recovery inspection. (verification pending).
  - [x] Implementation: Private move intent records and read-only hash-based interruption inspection; regression cases added. (verification pending).
  - [x] Implementation: Apply conservative reference guard to same-directory moves through move API. (verification pending).
  - [x] Implementation: Conservative cross-directory movement for unlinked libraries, no-clobber creation, stale-hash checks and desktop control; reference migration remains outstanding. (verification pending).
  - [x] Implementation: library search by title, path and ID, creation and guarded same-directory rename with IPC and desktop controls (2802b24; verification pending).
  - [x] Implementation: phase-marker hash-bound linked-move resume after `destination-created` / `references-applied` (`phase_bound_resume_after_destination_created`; cargo test core, 2026-12-01). Destination ownership still requires journal phase + proposed bytes.
  - [x] Implementation: same-directory rename resume when both paths retain identical expected bytes (`resume_rename_document`; IPC + desktop control; `resume_completes_interrupted_same_directory_rename` passed, 2026-12-01).
  - [x] Implementation: DESIGN.md app-shell IA replaces stacked engineering fieldsets — Welcome/Library/Document (Edit·Metadata·Approve·History)/Reviews/Publish/Brand/Workspace/Tools; Australian English chrome; skip link + focus + reduced-motion retained; recovery/ops demoted under Tools (`npm test` 116; `npm run build`; `cargo check`, 2026-12-01). Browser DOM check of the welcome screen passed (2026-12-02). Folder picker added via `tauri-plugin-dialog` 2.9.0 (MIT OR Apache-2.0; Rust 1.94.0 pin) with `Choose folder…` plus typed fallback and resolved-path text (`FolderField.test.tsx`; `npm test` 118 passed; `npm run build`; `cargo check` on 1.94.0). Native dialog interaction inside the Tauri window is not yet demonstrated; the dev browser has no IPC, so Library→Edit→Approve→Publish click-through is still outstanding.
  - [x] Implementation (2026-12-03): unlinked and linked document move/rename (`MoveDialog.tsx`) exposed from `Library` and `DocumentTab` header with preflight/rewrite preview, tab/active-path update and `MoveRecoveryTools.tsx` in `Settings > Maintenance` (`App.migrated.test.tsx`, 4 tests).
  - [ ] Accessibility acceptance; destination ownership proof beyond phase markers.
Gate: offline workspace survives restart, external edits and index deletion.

## Phase 2 — authoring (0.2)

- [ ] P2-01 Production format adapter, semantic model and conformance fixtures.
  - [x] Implementation: bounded flat semantic tables with column alignment, Markdown serialisation, HTML column headers and Typst repeating header generation; regression cases added (verification pending).
  - [x] Implementation: flat tight ordered/unordered semantic lists, round-trip regression cases and HTML/Typst generation (verification pending; nested and loose lists outstanding).
  - [x] Implementation: separate rich inline semantic parser for nested emphasis, strong, strike, code, links and breaks; regression tests (4c09cd8; verification pending).
  - [x] Implementation: rich inline Markdown serialisation with semantic equality guard and regression tests (a6dea6e; verification pending).
  - [x] Implementation: recursive TypeScript rich list projection with ordered starts, multi-paragraph items and bounded nesting; regression cases (verification pending; native parity and tight/loose syntax outstanding).
  - [x] Implementation: single-paragraph loose lists (`loose` on ListItem), HTML `<li><p>` and round-trip (`loose_lists_roundtrip`; format tests 41 passed, 2026-12-01). Multi-paragraph items remain rejected.
  - [x] Clean-up (2026-12-03): Phase-0 parser (`crates/format/src/lib.rs`), prototype CLI (`crates/format/src/main.rs`) and `spikes/typst/` fixtures retired; `tests/fixtures/semantic-parity.json` Rust check migrated onto `rich::parse` (`crates/format`: 40 tests passed, `clippy --all-targets -- -D warnings` clean).
  - [ ] Editor/renderer parity for remaining blocks and production integration.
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
  - [x] Implementation: visual inline code and simple http(s)/relative links under rich eligibility; toolbar controls; editor tests include round-trips (`npm test` 96 passed, 2026-12-01). Nested marks/cross-adapter full conformance outstanding.
  - [x] Implementation: nested strong/emphasis visual eligibility and round-trip cases (`***nested***`, nested inner marks); source alert insert helper (`npm test` 100 passed, 2026-12-01; cross-adapter full conformance outstanding).
  - [x] Implementation: shared `rich-inline-parity.json` corpus (native parse/HTML/Typst + visual entry); visual links limited to http(s)/mailto; CommonMark-style nested list indent gate (`npm test` 111 passed, format shared corpus, 2026-12-01).
  - [ ] Mark normalisation breadth, autosave and runtime acceptance.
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
  - [x] Implementation: GIF frame walk with frame/aggregate pixel rejection (`rejects_excessive_gif_frames`; format tests, 2026-12-01). Full pixel decode still deferred.
  - [ ] Full decoding and offline renderer runtime compatibility.
  - [x] Implementation: rich Markdown image semantics and round-trip regression (d4039f5; verification pending).
  - [x] Implementation: bounded content-addressed raster asset import and deduplication regression (83d518f; verification pending).
  - [x] Implementation: document-relative asset references, IPC and desktop import with copyable Markdown (9ae0671; verification pending).
  - [x] Implementation: source table builder column alignment controls and Markdown alignment regression cases (verification pending).
  - [x] Implementation: source block insertion preserves existing bytes and CRLF convention, with empty-body and separator regression cases (verification pending).
  - [x] Implementation (2026-12-03): `ImportAssetDialog.tsx` exposed from `VisualEditor.tsx` (`+ Insert` / `/` `Image`) and `DocumentTab.tsx` Source view (`Import image…`), importing PNG/JPEG/GIF into `assets/` and inserting Markdown image attributes while flushing prior visual edits (`App.migrated.test.tsx`, 2 tests).
  - [ ] Image decoding/resource validation, table editing and safe paste.
- [ ] P2-04 Alerts, footnotes, directives and image attributes; gate each feature by round-trip tests.
  - [x] Implementation: preliminary GitHub alert kind model, single-paragraph parsing/serialisation, HTML and Typst rendering and round-trip case (verification pending).
  - [x] Implementation: source-mode alert authoring helper and desktop insert control (`markdownAlert`; sourceInsert tests, 2026-12-01).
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
  - [x] Implementation: working-source include scan picker + guarded unique replace (`listWorkingComponentReferences`; sourceInsert tests, 2026-12-01).
  - [x] Implementation (2026-12-03): `Library.tsx` adds explicit `Duplicate ID` row badges and `Find by ID` lookup backed by `resolve_document_reference` (`App.migrated.test.tsx`, 1 test).
  - [ ] Full document-reference conformance and runtime acceptance.
- [ ] P2-06 Metadata form, validation diagnostics and keyboard/accessibility checks.
  - [x] Implementation: Conservative scalar-string metadata editing form with protected fields, body preservation and explicit YAML normalisation confirmation. (verification pending).
  - [x] Implementation: Saved-document metadata diagnostics desktop panel; editable metadata form remains outstanding. (verification pending).
  - [x] Implementation: structured required-field, unknown collection and duplicate-ID diagnostics with regression case and CLI (verification pending).
  - [x] Implementation: metadata form binds pending edits to the original source and blocks stale application after source changes (verification pending).
  - [x] Implementation: scalar metadata editing alongside preserved non-string fields, protected replacement checks, CRLF and no-op preservation, regression cases (verification pending).
  - [x] Implementation: range-based existing scalar replacement with unrelated YAML byte preservation and regression cases (verification pending).
  - [x] Implementation: field-specific accessible edit labels and input length constraints in metadata controls (verification pending).
  - [x] Implementation: append new metadata fields without rewriting existing block YAML; reject flow mapping insertion and add regression cases (verification pending).
  - [x] Implementation (2026-12-03): `PropertiesInspector.tsx` wired into `DocumentTab.tsx` (`Check properties` via `metadata_diagnostics`, arbitrary scalar edit/add with protected-key rejection and unsupported-YAML protection, plus `Download .md copy`; `App.migrated.test.tsx`, 2 tests including accessibility sweep).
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
  - [x] Implementation: candidate withdrawal/supersession/approved-snapshot IPC and desktop status control (2026-12-01; runtime acceptance pending).
  - [x] Implementation (2026-12-03): `ApprovalActions.tsx` in `DocumentTab.tsx` Approval inspector tab adds candidate status & SHA-256 inspection, capture, withdrawal with reason, and forward supersession (`App.migrated.test.tsx`, 3 tests).
  - [ ] Complete dependency closure, return-to-draft lifecycle polish and runtime acceptance.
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
  - [x] Implementation (2026-12-03): `Reviews.tsx` exports formula-neutralised CSV registers (`document_register`), and `Published.tsx` surfaces published review reminders (`published_reminders`), published revision review schedule (`published_reviews`) and missing staff file restore (`publication_restore_missing`) (`App.migrated.test.tsx`, 2 tests).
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
  - [x] Implementation: tampered stage integrity rejection keeping staff empty, plus deterministic executable digest regression (`tampered_stage_stays_private_and_fails_seal`, `executable_digest_is_deterministic_for_versioned_renderer` passed, 2026-12-01; broader non-cooperating writer races outstanding).
  - [x] Implementation: approval capture rejects unrenderable PDF links; renderer identity via `--version`+size (avoids Windows whole-binary read PDF drift); approved PDF prepare/stage/ready/interrupt/resume (`approved_pdf_publication_compiles_and_preserves_staff_on_interrupt`, `compiles_happy_path_draft_pdf_when_typst_available`, 2026-12-01).
  - [ ] Non-cooperating writer race mitigation, superseded archive restoration policy and broader failure injection.
- [ ] P4-05 Dependency impact analysis, batch rebuild, substantive-change approval gate (US-09/10).
  - [x] Implementation: Desktop current dependency impact inspection, presentation rebuild preparation and replacement preflight. (verification pending).
  - [x] Implementation: deterministic dependency snapshot comparison and change classification with regression tests (verification pending).
  - [x] Implementation: working-library dependency impact scan with explicit unresolved-document diagnostics (verification pending).
  - [x] Implementation: committed-publication dependency comparison, presentation rebuild validation gate and private HTML rebuild planning (verification pending).
  - [x] Implementation: workspace-wide committed publication enumeration, mixed HTML/PDF rebuild planning and same-revision replacement dependency gate (verification pending).
  - [x] Implementation: committed replacement lineage selection, cycle/overlap rejection and current impact report (verification pending).
  - [x] Implementation (2026-12-03): `RebuildDialog.tsx` under `Published.tsx` exposes `Rebuild all` (approved + live revisions, explicitly excluding drafts) and `Apply branding to published documents` (guarded by `current_impact`, blocking cleanly when dependency review is required) (`App.migrated.test.tsx`, 2 tests).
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
  - [x] Implementation: opt-in Windows MSI configuration with offline WebView2 installer, pinned-toolchain/lockfile preflight and SHA-256 sidecar script; `build-windows-release.ps1` invokes local `tauri.cmd` (npm 12 `--config` workaround).
  - [x] Evidence (2026-12-01): MSI `PolicyLoop_0.0.1_x64_en-US.msi` built with sidecar SHA-256 `d76ff4326cc718679a016d405c015e5b0e08411f23393bf5131563dabe1cd2ad`; maintainer online install succeeded and GUI opened; bundled Typst at install `renderer\typst.exe` executes 0.13.1.
  - [ ] Clean-machine offline install acceptance and installer signing (ADR-013).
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
  - [x] Implementation: shell primary-nav landmarks, document pane tabs, skip-to-main/document targets and AppShell regression tests (`AppShell.test.tsx`, 2026-12-01). Maintainer keyboard acceptance still outstanding.
  - [x] Implementation (2026-12-02): final UI colour tokens in `docs/DESIGN.md` and `src/style.css` with a drift guard and WCAG contrast floors (`designTokens.test.ts`: amber text now uses `accent-ink`, control borders use `border-strong` at 3:1 or better); self-hosted Figtree and Source Serif 4 (ADR-014); icon navigation; Welcome folder separation and Library reorder (`WorkspacePanel.welcome.test.tsx`, `WorkspacePanel.library.test.tsx`). Evidence: `tsc --noEmit`, `vitest run` (12 files, 170 tests) and `vite build` passed locally; desktop and 390px browser screenshots reviewed against a mocked backend with synthetic documents (verification pending). Outstanding: Tauri-window run, contrast of the Tiptap selection and source editor in the installed app, keyboard-only pass, and restyling of the Governance, Publication, Configuration, Import and Operations panels.
- [ ] P6-05 User guide, admin setup, backup/restore, format reference, troubleshooting and release notes.
  - [x] Implementation: Quality guide instructions for synthetic performance, resilience and accessibility acceptance. (verification pending).
  - [x] Implementation: Release readiness and troubleshooting guide (docs/RELEASE_READINESS.md). (verification pending).
  - [x] Implementation: Preliminary desktop workflow documentation (docs/DESKTOP_WORKFLOW.md). (verification pending).
  - [x] Implementation: preliminary theme, template, output profile and CLI configuration guide (docs/CONFIGURATION.md).
  - [x] Implementation: USER_GUIDE.md, RELEASE_NOTES.md, CONFIGURATION admin setup section, DESKTOP_WORKFLOW refresh (2026-12-01).
  - [ ] Maintainer acceptance of complete troubleshooting coverage.
- [ ] P6-06 Execute every user story and quality gate; maintainer accepts scope exceptions explicitly.
  - [x] Implementation: Extended synthetic publication acceptance scenario for presentation replacement, competing reservations and historical restoration rejection (verification pending).
  - [x] Implementation: Synthetic checkpoint/review/approval/draft divergence/HTML publication/recovery acceptance scenario and documented invocation (verification pending).
- [ ] P6-07 Tag 1.0.0, publish verified installer/checksum and migration notes.
Gate: all mandatory acceptance tests pass; no unresolved critical data-loss/security defects.

## UX rebuild (ADR-015; plan in `docs/design-build-plan.md`)

Parent tasks stay unchecked until all acceptance criteria are demonstrated. Stories US-19 to US-23.

- [ ] UX-01 Workflow backend: derived document state and version, send for approval, approve, return, single-document publish, published listing, recent workspaces, reveal in folder.
  Evidence 2026-12-03: 5 `workflow.rs` tests pass (state/version/publish, second document unchanged, unrenderable refused, new policy, plus `publishes_single_document_with_pdf_when_typst_available` with pinned Typst 0.13.1 measuring 837 ms v1 and 971 ms v2 on debug build); 5 `src-tauri` `desktop::tests` pass covering recent-workspaces DI/file store, `open_in_shell` root/traversal/junction/symlink validation, end-to-end command-layer workflow + failure cases, and interrupted-publishing status/resume/rollback; `src-tauri` `cargo check` and `cargo clippy --all-targets -- -D warnings` clean. Blockers: commands not exercised in a running Tauri window; real Windows `explorer.exe` spawn untested.
- [ ] UX-02 Application frame: Welcome, Home, Library, Published, Review dates, tab strip, status bar, keyboard shortcuts.
  Evidence 2026-12-03: 27 `App.test.tsx`, 9 `App.accessibility.test.tsx` (`Ctrl+W`, `Ctrl+N`, `Ctrl+Tab`/`Ctrl+Shift+Tab`/`Ctrl+PageUp`/`Ctrl+PageDown`, tab strip arrow-key roving, skip link to `#main`, `aria-controls` + matching `tabpanel` IDs, dialog/tab close focus restoration) and 12 `labels.test.ts` tests pass; browser check against the fake backend at desktop width and `640×400` 200%-zoom emulation. Blockers: no global workspace status bar (document status bar covers save status and word count); Tauri-window run (UX-08).
- [ ] UX-03 Editor: Tiptap rich editing with protected unsupported content, real Source view, autosave, inspector.
  Evidence 2026-12-03: round-trip gated visual editor, cursor slash menu (`/`) and toolbar `+ Insert` popover for headings/lists/links/images (`ImportAssetDialog.tsx`), Source fallback with `Import image…`, autosave, conflict handling, inspector arrow-key roving, `PropertiesInspector.tsx` (scalar properties, `Check properties` diagnostics, `Download .md copy`), `ApprovalActions.tsx` (candidate status/capture/withdraw/supersede), `MoveDialog.tsx` (`Move / Rename` in document header), and restore-point `Compare` view (`App.test.tsx`, `App.features.test.tsx`, `App.migrated.test.tsx`). Blockers / documented gaps: quote and horizontal rule remain disabled pending round-trip rules (decision request in `docs/DECISIONS.md`); "Used in" inspector tab is omitted because backend `component_impact` only supports `components/` and `assets/` paths; in-place protected blocks and "Keep both" conflict copy not built; Tauri-window run (UX-08).
- [ ] UX-04 Workflow UI: contextual primary action, read-only enforcement, publish wizard with persistent result.
  Evidence 2026-12-03: end-to-end draft to published UI test against the fake backend (`App.test.tsx`), single-document PDF workflow test (`workflow.rs`), and command-layer Rust integration test (`src-tauri/src/desktop.rs` `command_layer_full_workflow_and_failure_cases`). Blocker: UI + IPC not yet run together inside a Tauri window (UX-08).
  Evidence 2026-12-03 (PDF publishing, ADR-017 & Draft PDF ADR-018): the Publish dialog shows **Formats**, the exact `pdf_unavailable_reason` and in-place **Choose Typst location…** / **Enable PDF publishing** actions, and disables Publish when `can_publish` is false (`src/app/PublishPdf.test.tsx`, 4 dialog tests). `DocumentTab` header **Preview as PDF** saves editable dirty drafts, checks `typst_status` (displaying exact `reason` when unavailable), compiles via `draft_pdf`, writes atomically into the isolated app-cache/temp preview dir (`policyloop-draft-previews`) via `save_draft_pdf`, and reveals via `open_in_shell` (`src/app/PublishPdf.test.tsx`, 2 Draft PDF tests; `render::tests::preview_uses_builtin_default_theme_without_mutating_workspace`; `desktop::tests::save_draft_pdf_writes_outside_workspace_and_reveals_safely`). Core: `workflow::tests::plan_reports_why_pdf_is_unavailable`, `enable_pdf_publishing_creates_upgrades_or_forks_profiles_without_staff_writes`, `failed_pdf_migration_keeps_staff_output_and_can_be_retried`, and `html_only_workspace_enables_pdf_and_republishes_with_pdf_when_typst_available` (real Typst 0.13.1: two web pages keep their bytes, two PDFs added, v2 republish includes PDF). Tauri layer: `desktop::tests::real_typst_publishes_pdf_through_command_layer` resolved `C:\Program Files\PolicyLoop\renderer\typst.exe` (`typst 0.13.1 (8ace67d9)`, source `program_files`) and published `doc-pol-001-bad8c268f8627261854020ba.pdf` (11,004 bytes) in a new workspace; in an HTML-only workspace, Enable PDF publishing added `doc-a-559aead08264d5795d390971.pdf` (11,604 bytes) and the v2 republish replaced it (11,169 bytes). Still blocked only by the Tauri-window run (UX-08).
- [ ] UX-05 Published, recovery prompts and Settings (branding, templates, workspace, backup, import, automation, maintenance).
  Evidence 2026-12-03: Published list (`Rebuild all`, `Apply branding to published documents`, `Published review schedule`, reminders and `Restore missing file` via `RebuildDialog.tsx` / `Published.tsx`), `Reviews.tsx` (`Export register (CSV)` + reminders), `Library.tsx` (`Find by ID`, `Duplicate ID` badge, `Move`), interrupted-save banner linking to `Settings > Maintenance` (`restore_recovery`, `MoveRecoveryTools.tsx` for interrupted moves/linked migrations), blocking interrupted-publishing dialog (`interrupted_publications` + Resume/Roll back), and first-class Settings pages (General + Publishing, Branding, Templates & collections, Backup + Welcome restore, Import DOCX, Automation, Maintenance — legacy "Show advanced tools" removed in Batch 6 / ADR-018) tested across `App.test.tsx` (27), `App.features.test.tsx` (8), `PublishPdf.test.tsx` (9) and `App.migrated.test.tsx` (16), alongside Rust core/Tauri tests (`publication::interrupted_listing_tests` 7, `src-tauri` `desktop::tests` 10). Deterministic approved PDF compilation verified via ADR-016 (`crates/core` 103 passed).
  Blockers: dialog and Settings pages not yet exercised in a running Tauri window (UX-08); backend lacks `list_automations` / `load_automation` IPC commands (Automation page documents local-only execution and accepts workspace IDs).
- [ ] UX-06 Accessibility acceptance (roles, focus, contrast, 200% zoom, maintainer keyboard pass).
  Evidence 2026-12-03: `App.accessibility.test.tsx` (9 tests covering skip link, `aria-controls`/`tabpanel`, `aria-live="polite"`, dialog/tab focus restoration, focus trap, Escape, roving tablists, and accessible control names), `designTokens.test.ts` (49 tests covering WCAG AA/3:1 colour pairs including `--brand-tint` on `--brand`), `prefers-reduced-motion`, and live browser inspection at `640×400` (`overflowX: false`, `editorHeight: 498px`, `inspectorHeight: 336px`) plus post-Batch-6 visual check across Home, Library, Document Visual/Source, Publish dialog, Settings > Publishing/Maintenance/Backup, and Published. Blockers: Windows screen-reader pass and maintainer keyboard pass inside Tauri window (UX-08).
- [ ] UX-07 Performance with 250 synthetic documents and PDF publishing time measurement.
  Evidence 2026-12-03: Rust `library_baseline` (`scan=160.9952ms`, `stable ID lookup=153.3344ms` for 250 synthetic documents, debug build), frontend `App.perf.test.tsx` (`summaries+published=3.9ms`, `Home=151.2ms`, `Library=357.7ms`, `filter=18.0ms`, `sort=118.5ms` after removing O(n²) fake-backend scans and memoising views), and `workflow::tests::publishes_single_document_with_pdf_when_typst_available` (`837.0016ms` v1, `970.8602ms` v2 lifecycle with Typst 0.13.1, debug build). Blockers: 250-document PDF batch build and UI performance in a Tauri window remain to be measured.
- [ ] UX-08 Documentation refresh (USER_GUIDE, DESKTOP_WORKFLOW, QUALITY, RELEASE_NOTES) and Tauri-window acceptance.
  Evidence 2026-12-03: `USER_GUIDE.md`, `DESKTOP_WORKFLOW.md`, `ARCHITECTURE.md`, `DECISIONS.md` (ADR-017/ADR-018), `QUALITY.md`, `design-build-plan.md`, `ponytail-audit-2026-12-03.md` and `RELEASE_NOTES.md` updated for Typst discovery, Enable PDF publishing, Preview as PDF and Batch 6 legacy retirement; Settings > General > Publishing shows Typst status (location, version, source or reason), file picker / typed path / clear, and Enable PDF publishing (`src/app/PublishPdf.test.tsx`, 9 tests). Blocker: Typst discovery from `resource_dir`, the native file picker and `app_config_dir` storage have not been clicked through in a running Tauri window.

## v1 blockers (remaining)

- Clean-machine **offline** MSI install (network off); online install + bundled Typst identity already evidenced 2026-12-01.
- In-app PDF publishing and Preview as PDF verification in a running Tauri window. The rebuilt app resolves Typst through `typst_status` (bundled → chosen location → `POLICYLOOP_TYPST` → Program Files; ADR-017), and the real Typst PDF path through the Tauri command helpers was evidenced 2026-12-03 (`desktop::tests::real_typst_publishes_pdf_through_command_layer` and `save_draft_pdf_writes_outside_workspace_and_reveals_safely`). A full UI click-through in a Tauri window is not yet recorded.
- Committed `src-tauri/icons/icon.ico` asset (currently gitignored and generated at build time by `scripts/generate-spike-icon.mjs` / `pretauri`, blocking Batch 5 gate 3).
- Installer code signing (ADR-013).
- Real process-termination, disk-full and read-only staff-output hardware sims (P6-03).
- Maintainer execution of full user-story / quality matrix (P6-06) then tag 1.0.0 (P6-07).
- Human GPL licence review of docs/LICENCES.md transitive Cargo crates, and of the bundled OFL-1.1 UI fonts (ADR-014).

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

- [x] Implementation: Windows renderer resource staging with explicit checksum/version inputs, bundled executable discovery and selection, bounded converter diagnostics and PDF envelope validation. MSI bundling and post-install Typst identity evidenced 2026-12-01; offline enforcement, signing and cancellation acceptance remain outstanding.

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
