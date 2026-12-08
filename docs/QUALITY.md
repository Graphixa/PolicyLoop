# Quality and release criteria

Current recovery verification: [8 December evidence](acceptance/2026-12-08-recovery.md). Current acceptance requirements: [coverage](acceptance/COVERAGE.md) and [native Windows journey](acceptance/WINDOWS_JOURNEY.md). The dated results below remain historical evidence; they do not describe the latest CI run.

## Test layers

Rust unit tests for schema, state transitions, hashes, path validation and dependency graph. Integration tests use temporary workspaces and fault-injected filesystem/render adapters. Frontend tests cover editor commands, metadata and diagnostics. End-to-end tests exercise create → edit → approve → publish → rebrand → restore. Use golden semantic trees and PDF text/layout checks; do not require byte-identical PDFs across renderer/font versions.

## Mandatory regressions

- Markdown round trip: nested lists, tables, Unicode, escaping, frontmatter, unknown blocks, invalid input.
- Approved revision isolation: new draft and changed shared clause cannot leak into theme rebuild.
- Publication failure: renderer error, disk full, locked destination, interrupted journal, partial batch; prior output retained or recoverable.
- Filesystem: traversal, symlinks, overlapping roots, duplicate IDs, case-insensitive collisions, external changes and concurrent local instances.
- Security: unsafe HTML, remote assets, untrusted templates, imported automation, resource exhaustion.
- Portability: open source in plain editor, delete/rebuild index, offline CLI, restore backup on clean Windows machine.

## CI and definition of done

Once scaffolded: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --no-fail-fast`, frontend lint/typecheck/test/build using pinned package manager, and Windows packaging smoke test. Because there is no root `Cargo.toml` workspace manifest, Rust commands must run against each manifest (`crates/format/Cargo.toml`, `crates/core/Cargo.toml`, `src-tauri/Cargo.toml`). CI must not use real policies or credentials.

Release requires all mandatory user stories verified, documented known limitations, no critical data loss/security issues, dependency licence review, offline installer, checksum, backup and migration instructions. Measure 250-document indexing and batch build on recorded hardware; establish thresholds after spike rather than inventing guarantees. Local publish does not certify remote sync or compliance.

## Synthetic performance and resilience checks

Run `cargo test --manifest-path crates/core/Cargo.toml --test library_baseline -- --nocapture` from the repository root. Record hardware, OS, build profile, scan duration and stable-ID lookup duration. The fixture creates 250 synthetic documents in a temporary workspace and checks that staff output stays empty. This is a measurement harness, not an established performance threshold.

Run the document resilience tests to check that destination collisions and oversized replacement requests preserve original bytes. Actual disk exhaustion, process termination, read-only staff output and external sync races require separate controlled Windows tests. Never perform failure injection against a live workspace.

Keyboard acceptance: verify skip navigation, visible focus, logical tab order, editor entry/exit, confirmation cancellation and screen-reader announcements on Windows. Reduced-motion styling is implemented; assistive-technology acceptance remains pending.

## Synthetic publication acceptance scenario

The core test `approved_only_publication_resumes_without_replacing_matching_files` exercises two documents from checkpoint and review through approval, draft divergence, HTML planning, staging, archive, readiness, interrupted commitment and resume. It asserts that unapproved planning fails, staff output remains empty before commitment, a conflicting external artifact blocks resume without overwrite, and final HTML contains approved rather than later draft content.

Run from the repository root with `cargo test --manifest-path crates/core/Cargo.toml approved_only_publication_resumes_without_replacing_matching_files`. Record actual results separately. This is controlled interruption, not a real process crash or PDF/Windows acceptance test.

## Recorded verification results (2026-12-03)

Environment: Windows 11 Pro, `Intel(R) Core(TM) i5-8400 CPU @ 2.80GHz`, 31.9 GB RAM, `rustc 1.94.0 (4a4ef493e 2026-03-02)`, local Typst at `C:\Program Files\PolicyLoop\renderer\typst.exe` (`typst 0.13.1 (8ace67d9)`). All Rust runs used the unoptimised `test` / `dev` profile.

Post-audit clean-up (Batches 1–5 of `docs/ponytail-audit-2026-12-03.md` + mechanical Clippy fixes): retired Phase-0 parser/CLI/Typst spikes (migrating `tests/fixtures/semantic-parity.json` onto `rich::parse`), unused `LibraryCache`/`Monitor` (`rusqlite`, `notify`), dead lifecycle/template/publication helpers, replaced legacy panels (`ImportPanel`, `OperationsPanel`, `CollectionPanel`, legacy `Visual` mode), `richSemantic`, `main.rs` lock boilerplate, and superseded docs (`PHASE_0.md`, superseded sections of `DESIGN.md`).

- `cargo test --manifest-path crates/format/Cargo.toml --no-fail-fast`: 40 passed, 0 failed (lib: 40, including `rich::shared_semantic_parity`).
- `cargo test --manifest-path crates/core/Cargo.toml --no-fail-fast`: 98 passed, 0 failed (lib: 94, bin `policyloop`: 3, integration `library_baseline`: 1).
- `cargo test --manifest-path src-tauri/Cargo.toml --no-fail-fast`: 5 passed, 0 failed (`desktop::tests` covering recent workspaces DI/store, `open_in_shell` root/traversal/symlink/junction checks, end-to-end command-layer workflow and failure cases, and interrupted-publishing listing/resume/rollback).
- `cargo check --manifest-path src-tauri/Cargo.toml`: clean (0 errors, 0 warnings).
- `cargo clippy --manifest-path crates/format/Cargo.toml --all-targets -- -D warnings`: clean (0 warnings, exit 0).
- `cargo clippy --manifest-path crates/core/Cargo.toml --all-targets -- -D warnings`: clean (0 warnings, exit 0).
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: clean (0 warnings, exit 0).
- `cargo fmt --check`: exits non-zero across pre-existing compactly formatted files in `crates/format`, `crates/core` and `src-tauri/src/main.rs`; `rustfmt --edition 2021 --check src-tauri/src/desktop.rs` passes cleanly.
- `cargo test --manifest-path crates/core/Cargo.toml --test library_baseline -- --nocapture`: 1 passed (`250 synthetic documents: scan=218.74ms, stable ID lookup=152.80ms` via direct filesystem scan without SQLite cache).
- `cargo test --manifest-path crates/core/Cargo.toml approved_only_publication_resumes_without_replacing_matching_files`: 1 passed.
- `cargo test --manifest-path crates/core/Cargo.toml publishes_single_document_with_pdf_when_typst_available -- --nocapture`: 1 passed (`workflow single-document PDF publish (v1) elapsed=837.0016ms`, `v2 lifecycle elapsed=970.8602ms` with pinned Typst `0.13.1`).
- `publication::publication_acceptance::approved_pdf_publication_compiles_and_preserves_staff_on_interrupt`: passes with pinned Typst `0.13.1` (deterministic PDF creation timestamp via ADR-016); skips cleanly only if pinned Typst `0.13.1` is absent.
- `npx tsc --noEmit`: exit 0 (clean).
- `npx vitest run`: 16 test files passed (16), 230 tests passed (230), including `src/designTokens.test.ts` (49), `src/app/App.test.tsx` (27), `src/app/App.accessibility.test.tsx` (9), `src/app/App.features.test.tsx` (8) and `src/app/App.perf.test.tsx` (1). Note: `App.test.tsx`'s `pauses autosave after a failure...` uses two 1800ms waits and runs close to Vitest's 5000ms default timeout (`~4.8–4.9s`) if CPU-contended.
- `src/app/App.perf.test.tsx` (250 synthetic documents in jsdom against `FakeBackend`): `summaries+published=3.3ms`, `Home=164.0ms`, `Library=213.5ms`, `filter=31.8ms`, `sort=151.6ms`.
- `npx vite build`: exit 0 (202 modules transformed; `LegacyApp` code-split into a lazy chunk).
- Browser layout inspection (`/?open=1` at `640×400` CSS px, simulating 200% zoom on `1280×800`): `overflowX=false` across Home, Library, Settings and Document editor (`editorHeight=498.5px`, `inspectorHeight=336.2px`, `statusHeight=27px`). Screen-reader and Tauri-window passes remain pending.

### PDF publishing fix (ADR-017, 2026-12-03)

Same environment. Covers Typst discovery (`typst_status`), the Settings > Publishing controls, the Publish dialog formats/reason, and `enable_pdf_publishing`.

- `cargo test --manifest-path crates/format/Cargo.toml --no-fail-fast`: 40 passed, 0 failed.
- `cargo test --manifest-path crates/core/Cargo.toml --no-fail-fast`: 102 passed, 0 failed (lib: 98, bin `policyloop`: 3, `library_baseline`: 1). The 4 new `workflow::tests` are `plan_reports_why_pdf_is_unavailable`, `enable_pdf_publishing_creates_upgrades_or_forks_profiles_without_staff_writes`, `failed_pdf_migration_keeps_staff_output_and_can_be_retried` and `html_only_workspace_enables_pdf_and_republishes_with_pdf_when_typst_available`. The last uses real Typst and skips only if pinned Typst is absent. It printed `enable_pdf_publishing migrated ["doc-a-559aead08264d5795d390971.html", "doc-a-559aead08264d5795d390971.pdf", "doc-b-df7e70e5021544f4834bbee6.html", "doc-b-df7e70e5021544f4834bbee6.pdf"]` and showed the existing HTML bytes unchanged.
- `cargo test --manifest-path src-tauri/Cargo.toml --no-fail-fast -- --nocapture`: 9 passed, 0 failed. The new tests are `typst_status_searches_bundled_configured_environment_then_program_files`, `typst_status_rejects_unsafe_or_wrong_candidates_with_reasons` (symlink, wrong name, wrong version, relative, `..`, inside workspace, outside resource folder, non-file), `typst_setting_is_vetted_before_saving_and_can_be_cleared`, and `real_typst_publishes_pdf_through_command_layer`. The last uses the same `resolve_typst` / `vet_publish_renderer` / `cmd_publish_document` / `cmd_enable_pdf_publishing` functions the Tauri commands call. Real-PDF output:
  - `Typst: C:\Program Files\PolicyLoop\renderer\typst.exe (Some("typst 0.13.1 (8ace67d9)"), ProgramFiles)`.
  - New workspace, first publish: `doc-pol-001-bad8c268f8627261854020ba.pdf (11004 bytes)`.
  - HTML-only workspace after Enable PDF publishing (migrated): `doc-a-559aead08264d5795d390971.pdf (11604 bytes)`.
  - v2 republish: `doc-a-559aead08264d5795d390971.pdf (11169 bytes)`.
  - HTML bytes were preserved and no interrupted publications remained.
- `cargo clippy --all-targets -- -D warnings` for `crates/format`, `crates/core` and `src-tauri`: clean (exit 0 each).
- `rustfmt --edition 2021 --check src-tauri/src/desktop.rs`: clean. `crates/core/src/workflow.rs` keeps its pre-existing compact formatting.
- `npx tsc --noEmit`: exit 0.
- `npx vitest run src/app/PublishPdf.test.tsx`: 7 passed. The 4 dialog tests cover the Formats row, the HTML-only reason with Enable PDF publishing, the missing-Typst reason with Choose Typst location, and Publish disabled for a PDF workspace without Typst. The 3 Settings tests cover status facts, choose/clear location, typed-path rejection, and Enable PDF publishing migrating published documents.
- `npx vitest run` (full suite): 17 files / 237 tests passed on a run with only this change. A later run, after another concurrent worker added `src/app/App.migrated.test.tsx`, gave 252 passed and 1 failed (`App.migrated.test.tsx`, "Priorities 6 & 7" metadata scalar editing, which is that worker's in-progress feature). Two earlier full runs had the documented `App.test.tsx` autosave test time out at 5000 ms under CPU load and cascade. `App.test.tsx` alone passes 27/27.
- `npx vite build`: exit 0 (210 modules transformed).
- Not verified: Typst discovery from the real `resource_dir`, the native file picker, and `app_config_dir` storage inside a running Tauri window.

### Legacy capability migration to `src/app/` (2026-12-03)

Same environment. Covers Priorities 1–7 (`src/app/ApprovalActions.tsx`, `MoveDialog.tsx`, `MoveRecoveryTools.tsx`, `ImportAssetDialog.tsx`, `RebuildDialog.tsx`, `PropertiesInspector.tsx`, hooks in `DocumentTab.tsx`, `VisualEditor.tsx`, `Library.tsx`, `Published.tsx`, `Reviews.tsx`, `SettingsSections.tsx`, `App.tsx`, `api.ts`, `fakeBackend.ts`, `types.ts`, and `.folder-*` / `.helper-text` rules copied into `src/app/app.css`).

- `npx tsc --noEmit`: exit 0 (clean).
- `npx vitest run`: **18** test files passed (18), **253** tests passed (253), including `src/app/App.migrated.test.tsx` (16 passed), `src/app/PublishPdf.test.tsx` (7 passed), `src/app/App.test.tsx` (27 passed; `pauses autosave after a failure...` given an explicit 15,000 ms timeout for parallel CPU load on Windows where it took ~5.17 s), `src/app/App.accessibility.test.tsx` (9 passed), `src/app/App.features.test.tsx` (8 passed), `src/app/App.perf.test.tsx` (1 passed: 250 docs `summaries+published=13.8ms`, `home=192.3ms`, `library=403.7ms`, `filter=20.1ms`, `sort=247.1ms`).
- `npx vite build`: exit 0 (210 modules transformed cleanly).
- `cargo check --manifest-path src-tauri/Cargo.toml`: exit 0 (clean).
### Legacy UI/IPC retirement & Draft PDF wiring (Batch 6 / ADR-018, 2026-12-03)

Same environment. Covers Batch 6 (`docs/ponytail-audit-2026-12-03.md`) and maintainer decisions **(a)–(d)** recorded in ADR-018: retiring `src/legacy/LegacyApp.tsx`, 7 legacy panel/shell modules, 4 legacy test suites, `src/style.css`, 5 legacy-only `icons.tsx` glyphs, Settings `"Show advanced tools"`, and 23 legacy-only `#[tauri::command]` handlers in `src-tauri/src/main.rs`; porting required `.folder-*` / `.pl-source-tools` rules into `src/app/app.css`; and wiring **Preview as PDF** (`DocumentTab.tsx`, `render.rs` in-memory default-theme fallback, `save_draft_pdf`, and `open_in_shell` draft-preview directory allowlist).

- `cargo test --manifest-path crates/format/Cargo.toml --no-fail-fast`: 40 passed, 0 failed.
- `cargo test --manifest-path crates/core/Cargo.toml --no-fail-fast`: 103 passed, 0 failed (lib: 99 including `render::tests::preview_uses_builtin_default_theme_without_mutating_workspace`, bin `policyloop`: 3, `library_baseline`: 1).
- `cargo test --manifest-path src-tauri/Cargo.toml --no-fail-fast`: 10 passed, 0 failed (`desktop::tests` including `save_draft_pdf_writes_outside_workspace_and_reveals_safely`).
- `cargo clippy --all-targets -- -D warnings` for `crates/format`, `crates/core` and `src-tauri`: clean (exit 0 each).
- `npx tsc --noEmit`: exit 0 (clean).
- `npx vitest run`: 14 test files passed (14), 242 tests passed (242), including `src/designTokens.test.ts` (49 passed against `docs/DESIGN.md` frontmatter), `src/editor.test.ts`, and `src/app/PublishPdf.test.tsx` (9 passed, including 2 Draft PDF preview tests).
- `npx vite build`: exit 0 — 200 modules transformed (down from 210); single JS bundle `879.79 kB` (`271.36 kB` gzip) vs pre-Batch-6 `936.05 kB` total (`881.58 kB` index + `54.47 kB` LegacyApp, `286.10 kB` gzip) -> **`-56.26 kB` JS (`-14.74 kB` gzip)**; CSS `34.57 kB` (`6.48 kB` gzip) vs `48.32 kB` (`9.70 kB` gzip) -> **`-13.75 kB` CSS**.
- Browser verification (`http://127.0.0.1:5173/?open=1` via `npx vite`, stopped afterwards): verified Home, Library, Document Visual/Source (`Import image…` / `SourceInsertPanel` + `Preview as PDF` missing-Typst exact reason banner), Publish dialog, Settings > General/Publishing, Settings > Maintenance (no `"Show advanced tools"`), Settings > Backup (`FolderField` `"Choose folder…"` button styling), and Published; zero 4xx/5xx resource failures.
- Not verified: running the retired-legacy build inside a live Windows Tauri window (deferred to UX-08) and committing a real `src-tauri/icons/icon.ico` asset (deferred to P6-01).
