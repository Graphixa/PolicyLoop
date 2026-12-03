# Design build plan

Implements `docs/UX_BRIEF.md` (ADR-015). Phases are ordered by dependency. A box is ticked only when its acceptance evidence has been run; evidence is recorded beneath the box. Roadmap tasks UX-01 to UX-08 in `docs/ROADMAP.md` mirror these phases.

Conventions:
- Rust owns the filesystem, lifecycle and publication (`crates/core`); React owns presentation. New orchestration lives in `crates/core/src/workflow.rs`, independent of Tauri.
- The UI never gains a second source of truth: derived state is computed from existing append-only records (ADR-015).
- New frontend code lives under `src/app/`. The previous panels are reachable under Settings > Maintenance (`src/legacy/LegacyApp.tsx`, lazily loaded) until each capability has a replacement.
- Tests: Rust unit tests with temporary workspaces; Vitest with an in-memory fake backend (`src/app/fakeBackend.ts`) that follows the same state and version rules. The fake also powers a browser preview in `vite` development only (`/?open=1`, synthetic data).

Evidence key, updated 2026-12-03 after the interrupted-publishing prompt and ADR-016 deterministic PDF fix: `cargo test` in `crates/core` = 93 lib + 3 bin + 1 integration (`library_baseline`) passed, 0 failed; `cargo check` in `src-tauri` clean; `npm test` (`vitest run`) = 14 files, 209 tests passed; `npm run build` (`tsc --noEmit && vite build`) succeeded. Earlier figures (all run on 2026-12-02, Windows, in this workspace): `cargo test -p policyloop-core --no-fail-fast` = 86 passed, 1 failed (the failure is pre-existing, see Risks); `cargo check` in `src-tauri` clean; `tsc --noEmit` clean; `vitest run` = 14 files, 201 tests passed; `vite build` succeeded.

## Phase 0 — Plan and decisions
- [x] `docs/UX_BRIEF.md` (brief, vocabulary, prototype review).
- [x] This plan, ADR-015 in `docs/DECISIONS.md`, roadmap tasks UX-01…UX-08, user stories US-19…US-23.

## Phase 1 — Workflow backend (UX-01)
Acceptance: derived state, version counting, one-call approval workflow and single-document publish are covered by Rust tests and exposed as typed Tauri commands. No staff write occurs before publish; failures preserve prior output.
- [x] `document_summaries(today)`: path, id, title, collection, owner, review date and status, derived state, latest restore point, edited-since-restore-point, last edited, live version and revision, published count, next version. Evidence: `workflow::tests::version_changes_only_on_publish_and_state_follows_workflow`.
- [x] `send_for_approval(path, expected, reviewer)`. Evidence: same test; `rejects_unrenderable_documents_before_approval` shows an unrenderable document stays a Draft with no restore point.
- [x] `approve_document(path, expected, actor)`. Evidence: same test (Approved, `approved_snapshot` valid).
- [x] `return_document_to_draft(path, expected, reason)`. Evidence: same test.
- [x] `publish_plan` (read-only preview: version, previous version, formats, filenames, replace flag, preview HTML) and `publish_document` (default theme and profile ensured; successor of the current publication; first publication commits, later ones apply the changed-set lifecycle). Evidence: first test asserts the plan writes nothing to the staff folder; `publishing_a_second_document_keeps_the_first_unchanged` shows document A's staff bytes unchanged and a tampered staff file blocking replacement.
- [x] `published_documents(today)` with per-file verification state. Evidence: second test.
- [x] `create_policy` (collection template default, custom template first, built-in policy skeleton when no default exists). Evidence: `new_policy_works_without_a_template_default_and_starts_as_an_unpublished_draft`.
- [x] Tauri commands `workspace_status`, `document_summaries`, `send_for_approval`, `approve_document`, `return_document_to_draft`, `publish_plan`, `publish_document`, `create_policy`, `published_documents`, `open_in_shell`, `recent_workspaces`, `remember_workspace`, `forget_workspace`, typed in `src/app/api.ts`. Evidence: `cargo check` clean. **Not yet exercised from a running Tauri window** (UX-08).
- Unverified: `open_in_shell` (Windows `explorer.exe`) and the recent-workspaces JSON store have no automated test.

## Phase 2 — Application frame (UX-02)
Acceptance: Welcome, Home, Library, Published and Review dates render from real commands (fake backend in tests); tabs behave per UX brief §4; keyboard operable; no console errors in a browser check.
- [x] Application state in `src/app/App.tsx`: workspace session, tabs, active view, dirty tracking, refresh with a sequence guard.
- [x] Shell: navigation, tab strip with `tablist` roles and arrow-key movement, close buttons, Ctrl+W, Ctrl+N, Ctrl+Tab/PageUp/PageDown, per-document status bar, `lang="en-AU"` (already in `index.html`). Evidence: `App.test.tsx` "tabs". Gaps: Ctrl+W and Ctrl+Tab are implemented but not covered by tests; no skip link; no global status bar (the document status bar covers saving state and word count).
- [x] Welcome with recent workspaces. Evidence: `App.test.tsx` "opening a workspace".
- [x] Home dashboard (recent, needs attention, once per document). Evidence: `labels.test.ts`, `App.test.tsx`.
- [x] Library (search, status and collection filters, sortable columns, empty states), Published, Review dates. Evidence: `App.test.tsx` "library", "published and recovery", "review dates".
- [x] Set review date action. Evidence: "review dates" test (writes `review_date`, the published document becomes a Draft while v1 stays live).
- [x] Component and store tests (19 tests in `src/app/App.test.tsx`, 12 in `src/app/labels.test.ts`).
- [x] Browser check against the fake backend in the in-app browser (Welcome, Home, Library, document, publish dialog, Settings with Advanced tools open; screenshots reviewed). No console error was observed in the sessions viewed; this was not automated.

## Phase 3 — Editor (UX-03)
Acceptance: open, edit, autosave and reopen without silent loss; unsupported content is protected; Source shows the real file; round-trip tests pass for each supported block.
- [x] Tiptap visual editor for the supported subset (paragraphs, headings 1 to 3, bold, italic, strikethrough, inline code, http(s)/mailto links, tight bulleted and numbered lists) gated by the existing `assertVisualEntry` and `applyVisualBody` round-trip. Quotes, code blocks, rules, hard breaks, underline and the trailing node are disabled so the editor cannot create content Markdown cannot hold. Evidence: `App.test.tsx` (edit saved with frontmatter and untouched bytes preserved; an unrepresentable edit is refused and nothing is written).
- [x] Rich toolbar (text style, marks, link bar, lists, indent, undo/redo) with tooltips and shortcuts. Not built: slash menu, quote and rule (need new round-trip rules first).
- [x] Documents the visual editor cannot round-trip open in Source with an explanation and are never modified. Evidence: table document test. Not built: in-place protected blocks inside the visual editor.
- [x] Autosave after 1.2 s of inactivity; failure pauses autosave and shows a retry; hash-guarded saves; locked documents are never saved. Evidence: three "autosave" tests.
- [x] External change handling: silent adoption when nothing is unsaved; otherwise a banner with Keep my changes, Use the version on disk (asks before discarding) and Compare. Evidence: two "external changes" tests. The "Keep both" copy from the brief is not built (see UX brief §9).
- [x] Inspector: Properties (owner and review date editable, title in the header), Outline, History (save restore point, restore), Approval. Not built: "Used in" (component impact) and restore point comparison.
- [x] Source view of the real file with the existing insert tools (tables, images, alerts, components).

## Phase 4 — Workflow in the UI (UX-04)
Acceptance: Draft → Awaiting approval → Approved → Published runs end to end against the real core in a Rust integration test and against the fake backend in the UI; the version number changes only at publish; read-only states enforced.
- [x] Contextual primary button (Send for approval, Approve, Publish, Create new draft) and Return to draft. Evidence: "document workflow" tests.
- [x] Publish dialog: Check, Preview (sandboxed iframe of the exact HTML), Publish vN, persistent Result with Show in folder. Evidence: workflow test asserts the backend `publish` call happens only after the explicit button.
- [x] Create new draft from Published without changing the live version label. Evidence: workflow test.
- [x] Read-only banners and enforced non-editability (editor `contenteditable=false`, no autosave). Evidence: "never autosaves a document that is locked for approval".
- Not yet done: a Rust test that drives the whole path through the Tauri command layer; the core path is covered by `workflow.rs` tests.

## Phase 5 — Published, recovery and settings (UX-05)
- [x] Published list: open file, show in folder, staff folder check, per-file warnings for missing or changed files. Evidence: UI test with the fake shell. The real `explorer.exe` call is untested.
- [ ] Launch-time recovery prompts. Done: a banner for interrupted saves (`inspect_recovery`), tested; a blocking prompt for interrupted publishing (Resume or Roll back) shown on workspace open, backed by the read-only `interrupted_publications` command. Evidence 2026-12-03: `publication::interrupted_listing_tests` (4) and `App.test.tsx` "interrupted publishing" (8). Not done: recovery record actions for interrupted saves (they remain in Settings > Maintenance), a lifecycle or replacement listing test, and a run in a Tauri window.
- [ ] Settings: You, Workspace, Publishing and Maintenance are built. Not built: Branding (theme editor with impact preview), Templates and collections, Backup, Import and Automation as first-class pages; all remain reachable through the legacy tools.

## Phase 6 — Quality and release evidence (UX-06 to UX-08)
- [ ] Accessibility: roles, labels, focus rings, dialog focus trap and Escape, `aria-sort`, reduced motion and the colour tokens are in place. Not verified: 200% zoom, screen reader pass, maintainer keyboard pass, tab panel `aria-controls`.
- [ ] Performance with 250 synthetic documents.
- [ ] Tauri-window run; clean-machine checks remain with P6-01.
- [ ] Documentation: `USER_GUIDE.md` and `DESKTOP_WORKFLOW.md` updated 2026-12-02. Not done: `QUALITY.md` and `RELEASE_NOTES.md`.

## Risks and open items
- Version numbering is derived by counting distinct published revisions per document; it must be documented as such in the user guide.
- Single-document publish re-renders the whole current selection; PDF output may be slow for large libraries (measure in Phase 6).
- PDF publishing needs the bundled Typst; HTML-only workspaces are supported and Settings says which formats are active. The PDF path was not exercised by the new workflow tests (they publish HTML only).
- `publication::publication_acceptance::approved_pdf_publication_compiles_and_preserves_staff_on_interrupt` was resolved on 2026-12-03 by pinning Typst `--creation-timestamp` to `FinalApproval.approved_at_unix` (ADR-016). `cargo clippy -D warnings` still reports older warnings in other modules.
- Existing legacy panels keep their direct commands; they remain subject to the same backend invariants. Their stylesheet loads globally once Advanced tools are opened; the new application was checked visually afterwards and was unaffected, but the CSS is not isolated.
- Editing a document's review date changes its bytes, so a published document becomes a Draft until re-approved and republished. The Set review date dialog says so.
- `src/tokens.css` was split from `src/style.css`; `designTokens.test.ts` reads the new file.
