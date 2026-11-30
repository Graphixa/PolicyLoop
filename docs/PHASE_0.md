# Phase 0 implementation evidence

Initial spike for P0-01 through P0-05. All roadmap tasks remain unchecked until verified. No production workspace, approval or publication features.

## Setup

Follow the pinned toolchain and locked build commands in [Contributing](../CONTRIBUTING.md).

## Renderer spike

Install Typst CLI (candidate 0.13.1). From spikes/typst run typst compile example.typ and typst compile second.typ. Change accent and heading_size in theme.yaml and repeat. Verify both PDFs visually and confirm JSON inputs unchanged. These are manually prepared semantic fixtures, not yet connected to the Markdown editor. Do not use for real publication.

## Evidence and limitations

This implementation was authored via GitHub integration. Local environment had Node 22.16.0 and npm 10.9.2 but no Cargo or Typst on PATH. Dependency installation, compilation, tests and GUI verification have not been performed. No lockfiles yet. Tiptap visual mode intentionally accepts only a conservative plain-text/heading subset; other syntax remains in source mode. The eligibility check is a preliminary guard, not a proof of lossless round trips. Export creates a draft copy; no overwrite or workspace persistence. No production data. CSS is plain CSS for the spike; Tailwind/shadcn remain planned.

## Next actions

P0-01: resolve and lock dependencies, inspect licence tree and run checks. P0-02: add actual Tiptap round-trip tests including paste and unsupported nodes, verify native window and export. P0-03: compare native parsers and establish typed adapter. P0-04: connect semantic model to Typst and test pagination/tables/fonts/logo. P0-05: verify two-document theme rebuild and offline distribution. P0-06: record conformance and gate decision.

## CI follow-up

Initial run 46257399299: npm install succeeded on Linux and Windows. Three of four format tests passed; the directive eligibility test failed. Windows TypeScript compilation failed due to duplicate incompatible Tiptap core versions; Cargo was skipped. Follow-up pins Tiptap transitive packages, rejects directive lines, adds diagnostic labels and real editor round-trip tests. These changes await CI confirmation. Roadmap remains unchecked.

## Second CI follow-up

Run 46258139521: Windows frontend build passed, original format suite passed (4 tests). Editor suite failed to load @tiptap/markdown under Vitest. Windows Cargo check failed because resolved Tauri transitive dependencies require Rust 1.92. Updated candidate toolchain to 1.92.0 and configured Vitest browser/module resolution and dependency inlining; effectiveness awaits CI. Added a renderer-neutral semantic subset with explicit rejection of unsupported blocks/marks and unit tests. This is an exploratory TypeScript adapter, not the final Rust parser. No roadmap gate completed.

## Third CI follow-up

Run 46259489083: frontend tests and build passed. Windows frontend build passed; Cargo failed compiling tauri-build 2.2 against newer transitive tauri-utils APIs. Changed Tauri Rust requirements to compatible major ranges as an exploratory resolution; lockfiles must be captured and committed before P0-01 completion. Added independent pulldown-cmark parser candidate and CLI with strict paragraph/heading subset, synthetic Markdown fixtures and CI rendering/theme regression. Parser consumes body only, not frontmatter, and does not yet implement the full dialect or parity corpus. CI now attempts Typst rendering and checks both PDFs change while Markdown hashes remain unchanged. PDF visual verification and reproducible locks remain outstanding. No roadmap gates marked complete.

## Fourth CI follow-up

Run 46259885169: frontend tests/build and native parser tests (2) passed; both Markdown-to-JSON conversions passed. Typst failed on contextual page counter; Windows Cargo reached application build script but required icon.ico. Added contextual footer and deterministic placeholder icon generation. Desktop CI now uploads lockfiles for inspection. No claim of PDF or native build success until next run.

## Fifth CI follow-up

Run 46261075641: frontend and format jobs passed, including two actual Typst PDF compilations and recompilations after theme changes; both Markdown hashes stayed unchanged and both PDF hashes changed. PDF artefacts uploaded. Windows Cargo check was still running at inspection. Added shared expected semantic fixtures consumed by both Rust and Tiptap tests to begin cross-engine parity verification. This corpus covers only simple headings, paragraphs and Unicode; full extension conformance, visual PDF inspection and lockfile capture remain open.

## Sixth CI follow-up

Runs 46261075641 and 46261297184 completed successfully, including Windows Cargo check and shared editor/native parity fixtures. Added multipage Typst fixture with automated page count and final paragraph checks. Began non-mutating workspace root validation in a separate core crate as preparatory P1 work; no workspace creation or publication writes enabled. Canonical root comparison is preliminary, not a complete defence against filesystem races, Windows aliases or symlink traversal. Phase 0 remains open pending lockfiles, licence review, full required conformance and visual PDF checks.

## Seventh CI follow-up

Run 46261757622 completed successfully, including core root tests and multipage PDF page-count/final-paragraph checks. Added preliminary read-only workspace manifest loader with bounded UTF-8 reads, strict schema version and name validation, and tests for invalid manifests and symlink rejection. YAML library selection is provisional pending maintenance/licence review; manifest fields are intentionally minimal. No production writes or race-safe path guarantees yet. Phase 0 gate remains open.

## Eighth CI follow-up

Run 46262149606 passed all jobs. Added preliminary exclusive-marker workspace initialisation for existing empty private roots, creating the documented directory skeleton and manifest without touching staff output. Partial failures retain the marker and created entries for inspection; no automatic deletion. Opening rejects incomplete initialisation markers. Caller must ensure exclusive access; full locking, race-safe filesystem operations and crash recovery remain outstanding. This is not exposed through desktop IPC yet.

## Ninth CI follow-up

Run 46262654120 passed all jobs, including initialisation tests. Added preliminary cooperative OS file-lock guard using fs2, retained lock file, release on guard drop, and tests for second-writer exclusion and symlink rejection. Core tests now also run on Windows. This is local advisory locking only; no distributed exclusion, hostile path race protection or write integration yet. Dependency selection remains provisional. Phase 0 remains open.

## Tenth CI follow-up

Run 46263306387 passed all jobs, including Windows and Linux local writer exclusion tests. Added preliminary guarded existing-document read/replacement, SHA-256 byte snapshots, bounded UTF-8 reads, relative Markdown path validation, same-directory temporary staging and final hash recheck. Tests cover successful replacement and preservation of external edits. This is not yet a production persistence contract: non-cooperating external writers can race the final check, directory durability and recovery journal are not implemented, and Windows reparse-point/ACL handling needs further verification. No desktop save integration yet. Phase 0 remains open.

## Eleventh CI follow-up

Run 46263829594 passed all jobs, including guarded replacement and external-edit preservation. Added guarded document creation using same-directory staging and persist_noclobber, with regression coverage for existing files, invalid paths and untouched publication output. Existing parent directories are required. This is a preliminary primitive, not yet a collection-aware creation workflow; journal, hostile path race protection, shared path validator refactoring and desktop integration remain open. Phase 0 gate remains open.

## Twelfth CI follow-up

Run 46264304342 passed all jobs. Added preliminary pre-replacement recovery records (original bytes encoded in YAML; manual inspection only), bounded in-memory library discovery and title extraction, a provisional collection schema validator, and typed desktop open/close/list/read commands with searchable React library. Desktop editing still exports copies; no save/create IPC enabled. Recovery records are not a transactional journal, collection validation is not wired to creation, library has no persistent index or watcher, and native UI runtime has not been tested. Phase 0 remains open; all new work awaits CI.

## Thirteenth CI follow-up — P0-01

2026-11-29: inspected logs of run 46264855584 at e2ffa6b: frontend 13 tests passed (3 files), Linux core 14 passed, Windows core 11 passed, native format 3 passed, Windows cargo check completed. All three jobs successful. Earliest unblocked task is P0-01 (pin toolchains/package manager, commit reproducible dependency locks, inspect licence compatibility and document exact setup); no predecessor. Return to Phase 0 gate before expanding product scaffolding. CI now explicitly installs npm 10.9.2, records tool versions, captures core lockfiles and exports npm dependency inventory. This is evidence collection, not a licence audit or locked build. Next: retrieve actual generated lockfiles, commit them and switch to locked installation; inspect transitive licences against repository licence. No task marked complete. New CI changes await execution.

## Desktop persistence integration

Added experimental typed snapshot IPC for native read/save/create and frontend save target tracking, conflict errors, dirty-buffer prompts and beforeunload warning. Existing core lock, staging, hash checks and recovery copies remain mandatory. Native window close behaviour, asynchronous UI interactions, collection-aware creation and transactional recovery require further testing; use synthetic workspaces only. Latest reproducibility CI was still running when this change began. No roadmap gate marked complete.

## Phase 1 coordinated increment

Run 46265391028 passed all jobs. Added native workspace initialisation UI, duplicate ID diagnostics in library listing, required string metadata validation helper, preliminary recovery hash classification and five-second library polling. Polling is not Notify monitoring and may race an in-flight refresh; no SQLite cache yet. Recovery classification is not connected to persisted records, collection validation is not yet enforced by save/create, and native runtime tests remain outstanding. No roadmap gates closed.

## Managed document enforcement

Run 46265705930 passed all jobs. Desktop create/save now require id, title, collection, existing validated collection YAML and its required string fields. Duplicate IDs and changes to existing IDs are rejected before persistence. Added integrated core regression test. Collection files currently require manual setup under collections/<identifier>.yaml; no collection editor yet. Raw persistence primitives remain available internally. Validation uses a fresh scan, not SQLite; external writers can still race checks. Phase 0/1 gates remain open.

## Collection authoring interface

Run 46266172732 passed all jobs. Added guarded no-clobber collection creation, bounded collection discovery, typed IPC and dynamic required-string metadata form with a generic Purpose/Scope draft starter. Draft preparation does not save automatically. Added core collection creation regression. Collection editing, typed fields, configurable templates, SQLite, Notify and transactional recovery remain open. No phase gates closed; native UI runtime not verified.

## Cross-group foundations

Run 46266577687 passed. Added recovery record intended hashes and read-only reconciliation IPC, SQLite projection rebuild helper (in-memory test only), Notify invalidation wrapper, pure lifecycle transition rules, and editor model round-trip guard. SQLite and Notify are not yet connected to desktop sessions; no persistent index or end-to-end UI test. Lifecycle rules do not create approvals or snapshots. Existing visual syntax restrictions remain. New dependencies provisional pending lock/licence audit. No phase gates closed.

## Desktop infrastructure integration

Run 46267078246 passed. Desktop sessions now own a disposable in-memory SQLite projection and native Notify watcher. Manual refresh and post-save refresh force a fresh scan; periodic refresh uses invalidation, with full scan fallback when watcher startup fails. Managed write validation still scans authoritative files. Added recovery inspection UI and cancellation of stale periodic refresh responses. Persistent on-disk cache, watcher event loss resilience, native runtime tests and transactional recovery resolution remain outstanding. No phase gates closed.

## Private revision checkpoints

Run 46267608267 passed. Added append-only numbered private source checkpoints, SHA-256 verification, summary, guarded IPC and history browsing. Regression covers stale hash rejection and preservation of previous source. These are not approved snapshots: dependencies, approval metadata, persistent lifecycle transitions, restoration and publication remain open. History currently loads full source for each revision, bounded per record but not aggregate; pagination required. No phase gates closed.

## Checkpoint restoration and roadmap evidence

Run 46268041689 passed. Added guarded restoration of a historical checkpoint into the working source using managed replacement and recovery backup; prior checkpoints remain unchanged. Added aggregate history read cap (not pagination) and cleared stale history on document detachment/creation/close. Roadmap now records verified subtasks with CI IDs; no parent task or phase gate is fully verified yet. Restoration tests and desktop compilation await CI. Approval and publication remain unavailable.

## Persistent review requests

CI 46268623844 passed; restoration checked off in roadmap. Added append-only checkpoint-bound review requests with local reviewer label, timestamp, content hash, duplicate protection, readback validation and desktop request/status controls. Reviewer label is not authenticated identity. Approval, return-to-draft, dependency pinning, comparison and register remain outstanding. New tests await CI. No parent gate closed.

## Dependency, review decision and comparison increment

CI 46269231694 passed. Added bounded explicit asset/component byte pinning helper, append-only return decision tied to review hash, desktop return/status controls and side-by-side source comparison. Dependency discovery and transitive closure are not implemented; approval remains blocked. Return decision does not mutate working source; resubmission requires a new checkpoint. No structured diff or dashboard yet. New tests await CI. Roadmap reconciled.

## Recursive component discovery spike

CI 46269777561 passed; return decisions, explicit pinning and comparison compilation checked off. Added recursive component discovery from pinned UTF-8 bytes with cycle and resource bounds. Line-based prototype is not Markdown-aware and does not discover images or other references; approval remains disabled. Tests await CI. No parent gate closed.

## Comparison and register foundations

CI 46270273171 passed; recursive component prototype checked off. Added parser code-block exclusion, bounded positional line comparison and basic private CSV register with formula-prefix neutralisation, tests and IPC. No aligned diff, review date dashboard, export UI or complete dependency discovery yet. Approval remains disabled. New tests await CI.

## Desktop comparison and register controls

CI 46271102375 passed; prior comparison, register and code exclusion subtasks reconciled. Added desktop changed-line view tied to the exact working buffer, cleared comparison when history changes, and private CSV preview/download. Browser/WebView download behaviour requires runtime acceptance testing; positional comparison is not aligned. Approval remains disabled. New frontend build awaits CI.

## P0-01 lockfile retrieval evidence

CI run 46272911918 completed successfully (frontend, desktop and format jobs). Retrieved desktop-lockfiles (15314816901) and native-format-lock (15315330198); archive SHA-256 digests match GitHub metadata. Archives contain package-lock.json, crates/core/Cargo.lock, src-tauri/Cargo.lock and format/Cargo.lock (destination crates/format/Cargo.lock), plus a second core lockfile. Direct Git access from the execution environment fails DNS resolution; the connected GitHub text-write API cannot directly ingest the local archive files. Lockfiles are not yet committed, locked CI has not run, and GPL-3.0 dependency compatibility remains unverified. P0-01 remains open. Do not enable approval or publication on this evidence.

## P0-06 reference-definition conformance

Commit 6f1bf15 adds native parser rejection of reference definitions, including unused definitions which otherwise produce no parser events, and regression coverage for ordinary bracketed text. This independent safety increment does not require resolving P0-01 or adding dependencies. Compilation and regression execution remain pending; P0-06 is not complete. Approval and publication remain disabled.

## Rendering and conformance follow-up

CI 46325633186 passed the multipage table, A4 geometry, repeated header and page-number checks. New increments centralise page furniture, add a synthetic local SVG logo, select Libertinus Serif, and exercise isolated local rendering with system fonts disabled. The theme rebuild now changes logo and theme while checking Markdown and semantic JSON hashes. This is not a network-isolated or clean Windows installation test. New checks await CI.

The native adapter remains restricted to plain paragraphs and headings; reserved directive lines are rejected. Visual mode is more conservative than native parsing. Lists, marks, tables, links, images, code, footnotes and directives are not supported end to end. The direct Typst table fixture does not establish Markdown table support. No approval or publication is enabled. Lockfiles, licence audit, parser comparison, full conformance, visual PDF inspection and offline distribution remain open. No parent gate closed.

## P0-01 locked build

Run [46326969766](https://github.com/Graphixa/PolicyLoop/actions/runs/46326969766) passed frontend, desktop and format checks at `f585503`. Its Windows and Linux core lockfiles matched byte for byte. The two npm lockfiles contained the same package paths and versions. The repository now uses the Windows npm lockfile and the CI-generated Cargo lockfiles. The workflow uses `npm ci` and Cargo's `--locked` option to detect missing or inconsistent locks.

On Windows, Node 22.16.0 and npm 10.9.2 installed from the lockfile. All 23 frontend tests passed, and the production build succeeded with a bundle-size warning. With Rust 1.92.0, the locked core and format suites passed 21 and 4 tests respectively, and the locked desktop check succeeded. The core crate emitted an unused-import warning.

All 229 npm lockfile entries declare a licence. Most use MIT, Apache-2.0, BSD or ISC terms. The other entries are `@csstools/color-helpers` (MIT-0) and `argparse` (PSF-2.0). Locked Cargo metadata for the Windows MSVC target reports no registry packages with missing licence metadata. Five desktop crates declare MPL-2.0 (`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext` and `selectors`). Before distribution, confirm source and notice obligations, including MPL secondary-licence eligibility, and review bundled binaries and fonts. See the [FSF licence list](https://www.gnu.org/licenses/license-list.html).

Locked CI [46332452366](https://github.com/Graphixa/PolicyLoop/actions/runs/46332452366) passed frontend, Windows desktop and format checks at `7210b5f`. See the completed feasibility licence review below.

For the renderer packaging review, start with the [Typst 0.13.1 licence and notices](https://github.com/typst/typst/tree/v0.13.1) and verify the font licences for the selected binary. [Mozilla's MPL guidance](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) describes the obligations for distributing the MPL crates in a larger work.

## P0-02 editor paste regression

Visual apply uses the same Markdown round-trip and syntax checks as the editor regression. ProseMirror plain-text paste survives serialisation, and rich paste that introduces bold formatting is rejected at apply. With Node 22.16.0 and npm 10.9.2, all 24 frontend tests and the build passed. [CI 46332893316](https://github.com/Graphixa/PolicyLoop/actions/runs/46332893316) passed at `2250d7d`.

On Windows, `cargo build --locked --manifest-path src-tauri/Cargo.toml` built the spike. In WebView2, a synthetic managed policy loaded, accepted a visual paragraph edit, accepted a bold Markdown edit in source mode, saved and reopened after an application restart. The on-disk Markdown contained both edits and retained the custom YAML field. The separate output directory stayed empty. Visual entry was blocked on the reopened source because bold remains outside the visual profile.

After reopening, an external edit was made while the source buffer had unsaved changes. Save reported `Document changed externally`. The external file's SHA-256 hash stayed the same, and the unsaved local edit remained in the buffer. This closes the P0-02 spike baseline. Full visual-format conformance remains in P0-03 and P0-06.

The first Vite run stopped with Windows `EBUSY` while watching a Cargo-generated executable. Excluding Cargo targets and generated Tauri files from Vite's watcher kept the loopback server available during the smoke test.

## P0-03 parser comparison and P0-04 PDF rendering

The parser comparison and renderer decision are in [ADR-009](DECISIONS.md#adr-009-phase-0-parser-and-renderer-paths). The locked headless CLI reproduced both semantic documents from Markdown. On Windows, Typst 0.13.1 compiled the JSON route and the corresponding generated Typst dictionary route with system fonts disabled. Poppler at 95 dpi produced matching PNG SHA-256 hashes for each pair. Both documents were single-page A4. The text fixture was six pages and the semantic table fixture was three pages, all 595.276 × 841.89 points. Visual inspection confirmed local branding, page numbers, repeated table headers and record 100. The table fixture feeds the same renderer through a synthetic semantic tree. Markdown table parsing remains outside the strict adapter subset.

## P0-01 renderer licence evidence and P0-05 offline check

The official Typst 0.13.1 Windows x64 ZIP includes the CLI, Apache-2.0 licence and upstream `NOTICE`. The [Typst lockfile](https://github.com/typst/typst/blob/v0.13.1/Cargo.lock) pins the matching [asset crate](https://crates.io/crates/typst-assets/0.13.1). The downloaded asset crate's SHA-256 matched the lockfile. Its notices identify SIL OFL 1.1 for Libertinus Serif, GUST Font License 1.0 for New Computer Modern and its math family, and Bitstream Vera terms with public-domain changes for DejaVu Sans Mono. The CLI listed exactly these four families with system fonts disabled. Preserve upstream CLI and font notices when packaging.

The Windows x64 CLI generated a single A4 page after copying the executable and local inputs to a fresh directory with empty package and cache directories. The [Linux CI format job](https://github.com/Graphixa/PolicyLoop/actions/runs/46334628421) passed the equivalent portable check in a separate network namespace and verified the PDF's Libertinus font and title. It also verified that both rendered PDFs changed after the theme and logo update and that all Markdown and semantic JSON hashes stayed the same. Clean Windows installer validation remains P6-01.

## P0-01 feasibility licence review complete

Locked Cargo metadata for the Linux x64 core and format graphs also showed no missing registry licence declarations. It added ISC inotify crates and permissive alternatives for the Linux platform crates. The Windows scan found no MPL Exhibit B notice in the five crates' packaged source files. The inspected dependency declarations and renderer notices revealed no mandatory commercial dependency or confirmed GPL-3.0 compatibility blocker for the spike.

P6-02 owns the audit of the actual installer payload. That audit must verify MPL secondary-licence eligibility and corresponding source availability, preserve applicable notices, and cover the selected renderer binary and its third-party components and fonts. The spike uses the existing WebView2 runtime, and the Windows executable was tested without an installer.

## P0-06 bare GFM autolinks

The native spike previously turned bare GFM links and email addresses into paragraph text. It now returns a diagnostic for possible autolinks, and visual entry keeps them in source mode. The guard intentionally rejects literal uses of the same markers. Regression coverage includes plain domains without an autolink prefix so they remain usable. See the [GFM autolink specification](https://github.github.com/gfm/#autolinks-extension-). The full Phase 0 conformance gate remains open.

The shared unsupported-Markdown corpus covers 20 cases outside the spike profile. It exposed an editor mismatch for an empty ordered list marker, such as `1.` on its own line. The visual gate now keeps that marker in source mode. The editor tests verify source preservation, and the locked Rust format tests verify native rejection. A Windows run of the built CLI confirmed that every case exits with an error and leaves stdout empty, so it emits no partial semantic JSON.

## P0-06 emphasis

A shared fixture checks asterisk bold, italic and combined emphasis in paragraphs and headings. The two adapters agree on the text and mark runs, and the editor reopens its serialised Markdown with the same marks. Existing plain JSON fixtures retain their previous shape. On Windows, the locked native adapter produced JSON for the emphasis sample, and visual inspection of the Typst 0.13.1 PDF confirmed bold and italic. The frontend build, 46 frontend tests and six locked format tests passed.

## P0-06 list increment

The native semantic model preserves nested bullet and numbered lists with paragraph-led items. The shared editor fixture round-trips bullets with one level of nesting and bold content in a child item. The native format suite preserves a numbered list starting at 3. The editor codec serialises that list starting at 1, so numbered lists remain source-only. Task lists and empty items remain gated. The Windows Typst render was inspected for nested bullets and numbering from 3. All 47 frontend and seven locked format tests passed, as did the frontend build.

## P0-06 strikethrough increment

A shared fixture round-trips double-tilde strikethrough mixed with bold in a bullet item. Tilde code fences remain outside the supported subset. The locked native CLI generated the sample JSON, and the Windows Typst PDF visibly crossed out the intended word. All 48 frontend tests, seven locked format tests and the frontend build passed.

## P0-06 inline code increment

The shared corpus verifies a single-backtick identifier and an angle-bracket literal through both adapters and the editor round trip. Typst uses inline raw text for semantic code runs. The Windows PDF displayed the fixture identifier in monospace. Fenced code remains outside the supported subset. All 49 frontend tests, seven locked Rust format tests and the frontend build passed.

## P0-06 fenced code increment

The shared fixture verifies a top-level triple-backtick block with a language label, angle brackets, asterisks, a blank line and leading spaces. Text stays literal in the semantic model and the editor round trip. A Windows Typst render confirmed the monospace layout and indentation. The locked Rust format tests, 49 frontend tests and the frontend build passed. Indented code and fence info attributes remain outside the supported native subset.

## P0-06 numbered-list round trip

The editor now serialises numbered lists from their stored start and indents nested blocks by the actual marker width. The shared fixture starts at 9 and nests a bullet under item 10. Both adapters agree on the tree, and the editor reproduces the fixture Markdown. Empty numbered items and standalone indented code remain gated. The frontend build, 50 frontend tests and seven locked format tests passed.

## P0-06 task-list increment

A shared fixture verifies checked and unchecked items, including exact Markdown on editor re-serialisation. The task extensions were already in the locked dependency tree and are now declared as a direct dependency. Windows Typst output showed both states beside the correct labels. All 52 frontend tests, seven locked format tests and the frontend build passed.

## P0-06 native Markdown table increment

The native adapter reads table alignment and inline cell marks. It checks each data row against its original source range because pulldown-cmark pads short rows and drops excess cells in its event stream. Ragged rows return a diagnostic. The Windows Typst run rendered a Markdown table with right-aligned bold text and retained the three-page pagination fixture. All 53 frontend tests and eight locked format tests passed. The visual table gate remains closed pending editor support.

## P0-06 visual tables

The editor uses the MIT-licensed Tiptap table package pinned to 3.7.0. The shared aligned-table fixture reproduces Markdown with bold cell text and column alignment. The editor insertion regression also reopens an edited table with empty cells. The comparison ignores only an empty terminal paragraph after a table, which StarterKit adds for cursor access. All 55 frontend tests, eight locked format tests and the frontend build passed. Advanced cell editing remains in P2-03.

## P0-06 relative document links

The shared fixture preserves an inline relative Markdown link with its label and destination. Visual links use plain labels, and the editor disables click navigation while editing. The native adapter rejects empty, parent-relative, titled and absolute destinations for the spike. The generated Windows PDF contained the expected relative URI annotation. All 59 frontend tests, eight locked format tests and the frontend build passed.

## P0-06 native image references

The native format suite verifies a standalone local raster image reference and plain alternative text. The spike renders the supplied 240 by 42 pixel synthetic image from the staging directory. A Windows PDF render confirmed the embedded image visually. The network-isolated CI fixture copies the image with the other local inputs. Workspace asset resolution and visual image editing remain open. All nine locked format tests passed.

## P0-06 visual image references

The shared fixture preserves a standalone raster reference and its alternative text through the native model and visual editor. The editor renders a caption and path with no image request, and a regression confirms that editing surrounding text preserves a terminal image. Asset import, preview and path resolution remain P2-03 and P4 work. All 61 frontend tests, nine locked format tests and the frontend build passed.

## P0-06 mixed-document conformance

The complete checked-in Typst Markdown sample now matches its semantic JSON in both adapters, including after visual save and reopen. This regression exposed an upstream task-list tokenizer consuming an incorrect span after leading blank lines and inserting stray text before the next block. The editor wrapper includes those blank lines in the consumed span. A shared soft-line-break fixture also verifies normalisation to a space without changing code blocks. All 63 frontend tests, ten locked Rust format tests and the frontend production build passed. Production conformance remains open.

## P0-06 NUL rejection

The shared rejection corpus now covers NUL characters in prose and fenced code. The native regression failed before the fix because the parser accepted the input, permitting Markdown NUL replacement. Both entry points now reject NUL before parsing, and source mode preserves the original text. All 65 frontend tests, ten locked Rust format tests and the frontend production build passed. Prior mixed-document stage CI passed in runs 46340470820 and 46340463905.

## P0-06 gate decision — 30 November 2026

The feasibility gate passes for the explicitly bounded spike profile in DOCUMENT_FORMAT.md. Required node families have shared semantic fixtures, editor save/reopen checks and actual PDF evidence recorded above. Unsupported constructs are rejected by the native adapter and retained in source mode by the editor. No paid dependency is required. Known restrictions are explicit: conservative links, standalone raster images, rectangular tables, bounded list syntax and source-only extensions. These are not claims of full CommonMark/GFM support or release readiness.

The new executable integration regression passes all 24 shared rejection cases after a valid heading, asserting nonzero status, a diagnostic and empty stdout. It also verifies the complete mixed fixture JSON and missing-file failure. All eleven Rust format tests passed on Windows. CI now runs this boundary check on both Windows and Linux. This replaces the earlier manual CLI-only evidence with a repeatable check. P2-01 still owns the production format contract and expanded conformance; P2/P4 own asset resolution and safe production rendering. Phase 1 may proceed without enabling approval or publication.
