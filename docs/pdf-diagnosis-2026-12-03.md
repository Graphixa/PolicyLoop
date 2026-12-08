# PDF Publishing Diagnosis (2026-12-03)

**Resolved 2026-12-03 by ADR-017.** All three causes below are fixed:

1. Renderer lookup: `typst_status` vets candidates in this order: bundled, chosen location, `POLICYLOOP_TYPST`, then Program Files.
2. UI: the Publish dialog shows Formats and the reason, and Settings > Publishing shows Typst status and holds the actions.
3. Profile lock-in: an unused HTML-only profile is upgraded, and a used one migrates through `enable_pdf_publishing`.

The evidence is in `QUALITY.md` under "PDF publishing fix". The analysis below is kept as the record.

## Summary

Publishing a single document through the rebuilt desktop UI (`src/app/PublishDialog.tsx`) produces HTML only — no PDF — because of three compounding causes across Tauri, the new frontend, and core workflow profile creation:

1. **Primary cause (Tauri renderer lookup):** `bundled_typst` (`src-tauri/src/main.rs:195-207`) only checks `<resource_dir>/renderer/typst.exe`. In debug/dev builds (`src-tauri/tauri.conf.json:23-25` has `bundle.active: false`; `src-tauri/renderer` is only staged temporarily by `scripts/build-windows-release.ps1:23-42`), that file does not exist. On this machine, `src-tauri\target\debug\policyloop.exe` (built 2026-12-03 10:47 PM) has no `src-tauri\target\debug\renderer\typst.exe`, even though pinned Typst `0.13.1` IS installed at `C:\Program Files\PolicyLoop\renderer\typst.exe` (and in `src-tauri\target\release\renderer\typst.exe`). `bundled_typst` returns `Err("Bundled Typst is not installed")`, which `src/app/api.ts:149-155` swallows and converts to `null`.
2. **Secondary cause (UI):** Unlike the legacy panels (`src/PublicationPanel.tsx:9,15,34-35`, `src/ConfigurationPanel.tsx:14,32,52-53,78-89`), the new `PublishDialog` (`src/app/PublishDialog.tsx:36-39,57`) and `Settings` → General → Publishing (`src/app/Settings.tsx:65,127-130`) have no control to specify a trusted Typst executable path, choose/inspect output formats or profiles, or view why `bundled_typst` failed. When `bundledTypst()` returns `null`, `PublishDialog` sends `{}` as `PublishOptions`.
3. **Compounding cause (Core profile lock-in):** On the first publish with `renderer: None`, `WriterGuard::publish_document` (`crates/core/src/workflow.rs:337-345,436-437`) calls `ensure_default_profile("staff", renderer.is_some())`, permanently persisting `publications/profile-staff.json` with `pdf: false, html: true`. On every subsequent `publish_plan` (`workflow.rs:373-387`) and `publish_document` (`workflow.rs:437`), `output_profile("staff")` returns that existing HTML-only profile and `ensure_default_profile` is a no-op — **even if a valid Typst `0.13.1` renderer is later supplied**.

---

## End-to-End Trace & Exact Code Locations

### 1. Frontend (`src/app/`)
- `src/app/DocumentTab.tsx:683-694`: mounts `<PublishDialog path={path} hash={hashRef.current} title={title} ... />` with no format/renderer/profile props.
- `src/app/PublishDialog.tsx:36-39`: calls `api.bundledTypst()`, stores result in `renderer`, and calls `api.publishPlan(path, hash, typst ? { renderer: typst } : {})`.
- `src/app/PublishDialog.tsx:57`: calls `api.publish(path, hash, renderer ? { renderer } : {})`.
- `src/app/PublishDialog.tsx:110-118`: `<dl className="pl-facts">` shows `Version`, `Staff folder`, and `Files` (not `Formats` or `Profile`), and when `!plan.formats.includes('pdf')` always displays: `"PDF output is not available on this computer, so only the web page will be published."`
- `src/app/api.ts:125-126,149-155`: `publishPlan` invokes `publish_plan`; `publish` invokes `publish_document`; `bundledTypst` invokes `bundled_typst` inside `try/catch` and returns `null` on any error (discarding the Rust error reason).
- `src/app/Settings.tsx:65,127-130`: `Publishing` section calls `api.bundledTypst()`, sets boolean `pdf`, and renders static text only — no renderer path input, no diagnostic reason, no profile display or PDF enable/migration control.
- `src/app/fakeBackend.ts:104,330,396-398`: `typstPath` defaults to `null`, and `plan()` sets `formats = options.renderer ? ['html', 'pdf'] : ['html']`, hiding both the `bundled_typst` failure and the core HTML-only profile lock-in during Vitest runs.

### 2. Legacy UI Comparison (Why PDFs Worked Before)
- `src/PublicationPanel.tsx:9,15,34-35,41,59`: auto-populated `renderer` from `bundled_typst`, **and** provided a `"Trusted local Typst executable (absolute path; PDF only)"` text input + `"Use bundled Typst"` button, plus `prepare_profile_migration` to migrate to a successor profile.
- `src/ConfigurationPanel.tsx:14,27,32,52-53,78-89`: provided the same manual renderer path input and full output profile controls (create/load/replace unused/fork profile, defaulting new profiles to `pdf: true, html: false`).

### 3. Tauri IPC (`src-tauri/`)
- `src-tauri/src/main.rs:195-207`: `bundled_typst` resolves only `app.path().resource_dir()/renderer/typst.exe`, validates non-symlink regular file inside `resource_dir`, and checks `--version` contains `"0.13.1"`.
- `src-tauri/src/main.rs:610-622` & `src-tauri/src/desktop.rs:241-261`: `publish_plan` and `publish_document` forward `options: PublishOptions` unchanged to `WriterGuard`.
- `src-tauri/tauri.conf.json:23-25`: `"bundle": { "active": false }` (no `resources` copied for debug/dev runs).
- `src-tauri/tauri.windows-release.conf.json:25-28` & `scripts/build-windows-release.ps1:23-42`: `renderer/typst.exe` is only bundled during the release MSI build script and removed from `src-tauri/renderer` in the script's `finally` block.

### 4. Core (`crates/core/`)
- `crates/core/src/workflow.rs:337-345`: `ensure_default_profile(name, pdf)` creates `OutputProfile { schema_version: 1, name, pdf, html: true }` only when the profile does not yet exist; if `staff` already exists, it returns `Ok(())` unchanged.
- `crates/core/src/workflow.rs:348-360`: `publication_target` defaults to the first current publication's profile (or `"staff"` if none).
- `crates/core/src/workflow.rs:372-390`: `publish_plan` loads `output_profile(&profile_name)` if present, or synthesises `pdf: options.renderer.is_some(), html: true` if not found. `formats` and `files` are derived strictly from `profile.html` / `profile.pdf`. If `profile.pdf && options.renderer.is_none()`, it errors; if `!profile.pdf && options.renderer.is_some()`, it silently plans HTML-only.
- `crates/core/src/workflow.rs:436-437`: `publish_document` calls `ensure_default_profile(&profile, renderer.is_some())`, locking in `pdf: false` if the first publish has `renderer: None`.
- `crates/core/src/render.rs:110-134`: `pinned_typst_executable()` checks `POLICYLOOP_TYPST`, `C:\Program Files\PolicyLoop\renderer\typst.exe`, and `PATH` for exact version token `0.13.1`, but is gated behind `#[cfg(test)]` so production desktop code cannot use it.

---

## Empirical Verification (2026-12-03)

1. `cargo test --manifest-path crates/core/Cargo.toml publishes_single_document_with_pdf_when_typst_available -- --nocapture`:
   - **Passed** (`v1` elapsed `696.3ms`, `v2 lifecycle` elapsed `939.5ms`).
   - Passed because the test uses `#[cfg(test)] pinned_typst_executable()` (which found `C:\Program Files\PolicyLoop\renderer\typst.exe` v0.13.1) on a fresh temp workspace with no pre-existing HTML-only `staff` profile.
2. Local machine inspection:
   - `C:\Program Files\PolicyLoop\renderer\typst.exe`: **exists**, reports `typst 0.13.1 (8ace67d9)`.
   - `src-tauri\target\release\renderer\typst.exe`: **exists** (from 2026-12-01 release build).
   - `src-tauri\target\debug\policyloop.exe`: **exists** (rebuilt 2026-12-03 10:47 PM).
   - `src-tauri\target\debug\renderer\typst.exe`: **does not exist**.
   - `src-tauri\renderer\typst.exe`: **does not exist**.
   - `typst` on `PATH`: **not found**; `POLICYLOOP_TYPST`: **unset**.

---

## Minimal Fix Design

1. **Tauri renderer discovery & diagnostics (`src-tauri/src/desktop.rs` & `src-tauri/src/main.rs`):**
   - Add a structured `TypstStatus` command (e.g. `typst_status`) and helper in `desktop.rs` that validates candidates with the same security checks (absolute regular file, no symlinks, exact version token `0.13.1`) in priority order:
     1. Bundled `<resource_dir>/renderer/typst.exe` (must remain canonicalised inside `resource_dir`).
     2. User-configured trusted Typst path (stored in `app_config_dir`, optional).
     3. Trusted local install / dev fallback: `POLICYLOOP_TYPST` (when set) and `C:\Program Files\PolicyLoop\renderer\typst.exe`.
   - Return `{ path, version, source, reason }` so the UI can distinguish missing renderer, version mismatch, and symlink/validation rejection instead of collapsing errors to `null`.
2. **Core workflow plan diagnostics & HTML-only profile upgrade (`crates/core/src/workflow.rs`):**
   - Add `pdf_unavailable_reason: Option<String>` (or typed enum) to `PublishPlan` so core explicitly reports when `profile.pdf == false` despite `options.renderer.is_some()` vs when `options.renderer.is_none()`.
   - Preserve `OutputProfile` immutability (never mutate a used profile). Add a small workflow command (e.g. `enable_pdf_publishing(renderer)`):
     - If `staff` does not exist yet or is unused, create/replace it with `pdf: true, html: true` (`replace_unused_output_profile`).
     - If the current publication uses an HTML-only profile (e.g. `staff`), fork a distinct successor profile (e.g. `staff-pdf` with `pdf: true, html: true`) and run `prepare_profile_migration` → stage HTML+PDF → seal → archive → reserve & apply lifecycle so existing published documents gain PDFs safely and future `publish_document` calls inherit `staff-pdf`.
3. **Frontend UI (`src/app/PublishDialog.tsx`, `src/app/Settings.tsx`, `src/app/api.ts`, `src/app/types.ts`):**
   - **Publish dialog (`PublishDialog.tsx`):**
     - Add a `Formats` row in `<dl className="pl-facts">` (e.g. `Web page (HTML), PDF` or `Web page (HTML) only`) and show `plan.files`.
     - When `!plan.formats.includes('pdf')`, display the exact reason:
       - Renderer unavailable: show the backend reason (e.g. bundled Typst not installed / wrong version) and point to `Settings → General → Publishing`.
       - Workspace profile is HTML-only while Typst is available: explain that this workspace's current output profile publishes web pages only, and point to `Settings → General → Publishing` to enable PDF output.
   - **Settings → General → Publishing (`Settings.tsx`):**
     - Show Typst renderer status (path, source, version, or exact error reason) and active workspace output profile formats.
     - Add a trusted Typst executable path field (with save/clear and "Use detected Typst") and, when Typst `0.13.1` is available but the workspace's active profile is HTML-only, an `"Enable PDF publishing"` button backed by the new migration command.

---

## Regression Tests to Add

### Rust (`crates/core/src/workflow.rs` and `src-tauri/src/desktop.rs`)
1. `workflow::tests::html_only_profile_reports_reason_when_renderer_provided`: publish v1 with `renderer: None` (creates HTML-only `staff` profile), then call `publish_plan` with `renderer: Some(typst)`; assert `plan.formats == ["html"]` and `plan.pdf_unavailable_reason` reports the HTML-only profile (not missing renderer).
2. `workflow::tests::enable_pdf_publishing_migrates_html_only_workspace`: starting from an HTML-only published workspace, run `enable_pdf_publishing(typst)`, verify successor profile (`pdf: true, html: true`) becomes current with both `.html` and `.pdf` in staff output, and a subsequent single-document `publish_document` emits both HTML and PDF without losing prior files on failure.
3. `desktop::tests::resolve_typst_prefers_bundled_and_falls_back_safely`: DI unit test verifying lookup priority (bundled → configured → `POLICYLOOP_TYPST` → installed path), symlink rejection, non-`0.13.1` version rejection, and clear error reasons.

### Frontend (`src/app/App.test.tsx` / `src/app/App.features.test.tsx`)
1. `PublishDialog` with Typst available and HTML+PDF profile: passes `renderer` to `publishPlan` and `publish`, renders `Formats` containing `HTML` and `PDF` plus `.pdf` filename, and does **not** render the PDF-unavailable banner.
2. `PublishDialog` with Typst unavailable: renders `Formats` as HTML-only and displays the specific renderer-unavailable reason from `typstStatus`.
3. `PublishDialog` with Typst available but HTML-only workspace profile: displays the workspace-profile explanation rather than claiming PDF is unavailable on this computer.
4. `Settings` → General → Publishing: displays renderer status/reason, allows configuring/clearing a trusted Typst path, and triggers `"Enable PDF publishing"` when Typst is available on an HTML-only workspace.
