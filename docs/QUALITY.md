# Quality and release criteria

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
