# Architecture and technology stack

## Existing boundaries

There is **no root Cargo workspace**. The three independent manifests are crates/format/Cargo.toml (parser and HTML/Typst generation), crates/core/Cargo.toml (filesystem, governance, workflows, publishing and CLI) and src-tauri/Cargo.toml (desktop integration). Use [SETUP.md](SETUP.md) for manifest-scoped commands.

The React/Tiptap application lives under src/app; src/main.tsx chooses real Tauri IPC in the desktop and a synthetic fake backend in development browser previews only. A browser preview cannot validate native filesystem, dialog, shell or renderer integration.

Rust owns lifecycle, path validation, persistence and publication. workflow.rs orchestrates existing primitives and derives state/version from append-only records; UI state is not a second governance database. Library lookup uses bounded direct filesystem scans and explicit/interval refresh. SQLite and the native watcher were retired; do not restore them without measurements demonstrating a need.

Content is Markdown/YAML. Editor JSON is derived; approval candidates, revision history, publication journals/manifests and archives are durable records even when encoded as JSON. Do not delete them as caches. Workspace schema 1 is supported; changing the manifest version is not a migration.

## Dependency/render path

Working preview captures validated current components and image bytes. Approval preflight validates HTML and Typst using the same captured bytes that become the candidate. Final approval rejects changed dependencies. Approved preview/publication uses immutable source and dependency pins, never current draft assets. The shared preparation path is render::prepare_render_source; dependency expansion and image rebasing remain in dependencies.rs. Images are bounded and container-checked; full pixel decoding is not claimed.

Frontend capability checks use the same Marked lexer version already used by Tiptap, followed by existing source/model round-trip checks. The shared policyLists adapter preserves list paragraphs, ordered starts and CommonMark content-column indentation; its canonical Markdown is checked against the native procedure corpus. The native rich parser and shared fixtures define the renderer contract. Unsupported visual content remains in Source. Future broader editing must extend both paths with conformance evidence; accepting a lexer token alone is not native compatibility proof.

## Workspace and safety

Private source contains workspace.yaml, content/, collections/, components/, assets/, themes/, layouts/, automations/, history/, publications/ and private runtime/recovery records. Staff output is a separately configured root. Reject overlap, traversal and symlink escapes. One administrator publishes per workspace; local locks are not distributed locks.

Approved snapshots are immutable. Stage and archive output before journalled commitment; retain previous output on render failure and recover partial filesystem operations explicitly. Cloud folders are not transactional and local publication does not establish remote delivery. Presentation rebuilds retain pinned substantive content and block unresolved changes. Headless operations use the same core and do not require a WebView.

### Interrupted-publishing IPC

Unfinished publication transactions live under `publications/` (`{id}.prepared.json` without matching `{id}.committed.json` or `{id}.aborted.json`) and are surfaced to the desktop UI through a read-only inspection command paired with the existing recovery commands in `src-tauri/src/main.rs`:

- `interrupted_publications() -> InterruptedPublication[]` (read-only; writes nothing and limits enumeration to 20,000 directory entries / 1,000 interrupted IDs). Each item has JSON shape:
  - `transaction_id`: `string`
  - `kind`: `"prepared" | "commit_started" | "lifecycle" | "replacement"` (`InterruptedKind`, `snake_case`)
  - `profile`: `string | null` (output profile name when the prepared journal is readable)
  - `files`: `string[]` (planned staff output filenames)
  - `stage`: `"missing" | "incomplete" | "verified" | "invalid" | null` (`StageInspection`, `snake_case`)
  - `can_resume`: `boolean` (`false` when `kind === "prepared"` or `problem !== null`)
  - `can_roll_back`: `boolean` (`false` when `kind === "commit_started"` or `problem !== null`)
  - `problem`: `string | null` (populated if the journal, stage or reservation record is missing, corrupt or mismatched; disables both actions)

Recovery dispatch by `kind` (call `bundled_typst() -> string`, which returns the Typst path resolved by `typst_status` from any trusted source, when resolving `renderer: string | null`; if unavailable, pass `null` for HTML-only transactions):

- `"prepared"` (private stage only; staff folder untouched):
  - Roll back / abandon: `publication_abort({ id }) -> null`
  - Resume: disallowed (`can_resume: false`)
- `"commit_started"` (`{id}.committing.json` present; staff writes may be partial):
  - Resume: `publication_resume({ id, renderer }) -> null`
  - Roll back: disallowed (`can_roll_back: false`; core `abort_publication` refuses once commitment starts)
- `"lifecycle"` (`{id}.lifecycle.json` present):
  - Resume: `lifecycle_apply({ id, rollback: false, allowRemoval: false, renderer }) -> null` (Tauri 2 maps camelCase `allowRemoval` to Rust `allow_removal`)
  - Roll back: `lifecycle_apply({ id, rollback: true, allowRemoval: false, renderer }) -> null`
- `"replacement"` (`{id}.replacement.json` present):
  - Resume: `publication_replacement_execute({ id, renderer }) -> null`
  - Roll back: `publication_replacement_rollback({ id, renderer }) -> null`

### PDF rendering and output profiles (ADR-016, ADR-017)

PDF is produced by the trusted Typst CLI, pinned to `0.13.1` (`workflow::PINNED_TYPST_VERSION`). The desktop layer finds it; the core only runs the path it is given and records the executable digest in each publication.

- `typst_status() -> TypstStatus` (`src-tauri/src/desktop.rs` `resolve_typst`, with an injected `TypstProbe` for filesystem and process access): `{ path: string | null, version: string | null, source: "bundled" | "configured" | "environment" | "program_files" | "none", reason: string | null, configured: string | null, rejected: string[] }`. Search order: `<resource_dir>/renderer/typst.exe` (must resolve inside the resource folder), the administrator's chosen location (`<app_config_dir>/typst-renderer.json`, never in the workspace), `POLICYLOOP_TYPST`, then `C:\Program Files\PolicyLoop\renderer\typst.exe`. Each candidate must be an absolute path to a regular, non-symlink file named `typst.exe`, outside the open workspace folders, whose `--version` output contains the exact token `0.13.1`. A missing bundled or Program Files copy is not reported; any other rejection is listed in `rejected` and `reason`.
- `set_typst_path({ path: string | null }) -> TypstStatus`: vets and saves the chosen location, or clears it. A rejected location is not saved, and the error is the reason.
- `bundled_typst() -> string`: compatibility command that returns `typst_status().path` or fails with its `reason`.
- `publish_plan` / `publish_document` / `draft_pdf`: a renderer from the front end is vetted as above and replaced with its canonical path before the core runs it. For `draft_pdf`, if `theme == "default"` and `themes/default.yaml` has not been written yet, `render::render_snapshot_with_pins` uses the built-in default `ThemeTokens` in memory without mutating `themes/` or `staff/`.
- `save_draft_pdf({ path, bytes }) -> string`: validates the PDF envelope (`%PDF-...%%EOF`, `<= 64 MiB`), sanitises the document stem to `<stem>-draft-preview.pdf`, writes atomically into `<app_cache_dir>/policyloop-draft-previews` (falling back to `<temp_dir>/policyloop-draft-previews`), and verifies there is no symlink/overlap with workspace `source` or `output` roots. `open_in_shell({ path, reveal: true })` permits revealing `.pdf` previews inside `policyloop-draft-previews` while preserving strict `!reveal` published-staff-only rules.
- `PublishPlan` adds `can_publish: boolean` (false when the profile needs PDF and no renderer was supplied) and `pdf_unavailable_reason: { kind: "renderer_missing" | "workspace_html_only" | "other", message } | null`.
- Profile selection: the profile of the first current publication; when nothing is current, `staff`, or `staff-pdf` if `staff` is HTML-only and an HTML+PDF `staff-pdf` exists. A missing default profile is created as HTML+PDF when a renderer is supplied (HTML-only otherwise). An unused HTML-only default profile is upgraded with `replace_unused_output_profile` on the same condition. Profiles with history are never changed.
- `pdf_publishing_status() -> { profile, formats, published_documents, next_step }` and `enable_pdf_publishing() -> { profile, change, transaction_id, files }`, where `next_step` and `change` are one of `already_enabled | created | upgraded | forked | migrated`. The Tauri command supplies the renderer from `typst_status`, never from the front end. `migrated` forks `<profile>-pdf` (HTML+PDF) and runs `prepare_profile_migration` → stage HTML/PDF → seal → archive → ready → `reserve_lifecycle` → `apply_lifecycle` with the current approved revisions. Errors before the lifecycle abort the transaction and leave staff output untouched; an interrupted lifecycle appears in `interrupted_publications`.

### Desktop IPC command surface (`src-tauri/src/main.rs`, 112 commands)

Following Batch 6 / ADR-018, 23 legacy-only IPC wrappers (`list_documents`, `create_document`, `request_review`, `review_request`, `return_to_draft`, `returned`, `review_dashboard`, `approve_candidate`, `create_custom_draft`, `create_default_draft`, `read_profile`, `replace_profile`, `fork_profile`, `prepare_profile_migration`, `publication_stage_inspect`, `publication_staff_inspect`, `publication_replacement_events`, `publication_replacement_restore`, `publication_replacement_inspect`, `lifecycle_inspect`, `lifecycle_cancel`, `linked_move_plan`, `inspect_move`) are removed; underlying `crates/core` methods and CLI subcommands remain intact. The 112 active `#[tauri::command]` handlers are:

- **Workspace & shell (8):** `workspace_status`, `open_workspace`, `initialise_workspace`, `close_workspace`, `open_in_shell`, `recent_workspaces`, `remember_workspace`, `forget_workspace`.
- **Single-document workflow (9):** `document_summaries`, `create_policy`, `send_for_approval`, `approve_document`, `return_document_to_draft`, `publish_plan`, `publish_document`, `published_documents`, `interrupted_publications`.
- **Editing, checkpoints, assets & components (16):** `read_document`, `save_document`, `inspect_recovery`, `restore_recovery`, `checkpoint_document`, `list_revisions`, `restore_checkpoint`, `compare_revision`, `import_document_asset`, `metadata_diagnostics`, `resolve_document_reference`, `list_component_paths`, `validate_component_reference`, `component_impact`, `document_register`, `resume_rename_document`.
- **Moves & linked migrations (13):** `move_preflight`, `move_unlinked_document`, `list_move_records`, `retry_move`, `linked_move_preview`, `reserve_linked_move`, `execute_linked_move`, `inspect_linked_move`, `list_linked_migrations`, `resume_linked_move`, `rollback_linked_move`, `migration_progress`, `acknowledge_migration`.
- **Approval escape hatches (7):** `capture_candidate`, `candidate_digest`, `withdraw_candidate`, `supersede_candidate`, `candidate_withdrawal`, `candidate_supersession`, `approved_snapshot`.
- **Typst & PDF publishing (8):** `typst_status`, `set_typst_path`, `bundled_typst`, `pdf_publishing_status`, `enable_pdf_publishing`, `draft_preview`, `draft_pdf`, `save_draft_pdf`.
- **Themes, collections & custom templates (13):** `list_themes`, `create_theme`, `theme_digest`, `replace_theme`, `list_collections`, `create_collection`, `list_custom_templates`, `create_custom_template`, `custom_template_snapshot`, `replace_custom_template`, `custom_default`, `set_custom_default`, `clear_custom_default`.
- **Publication, batch rebuild & lifecycle recovery (24):** `list_profiles`, `create_profile`, `current_impact`, `published_reviews`, `published_reminders`, `publication_prepare`, `publication_plan`, `publication_stage_html`, `publication_stage_pdf`, `publication_seal`, `publication_archive`, `publication_ready`, `publication_commit`, `publication_resume`, `publication_abort`, `publication_rebuild`, `publication_manifest_changes`, `publication_replacement_check`, `publication_replacement_reserve`, `publication_replacement_execute`, `publication_replacement_rollback`, `publication_restore_missing`, `lifecycle_reserve`, `lifecycle_apply`.
- **Backup, DOCX import & automation (14):** `backup_workspace`, `verify_backup`, `restore_backup`, `resume_backup_export`, `backup_inspection`, `backup_reconcile`, `inspect_restore_target`, `convert_docx_review`, `accept_docx_review`, `discard_docx_review`, `create_automation`, `automation_plan`, `automation_run`, `inspect_builtin_attempts`.

## Theme and automation

YAML tokens control typography, colour, spacing, page layout, logo and table/callout styling. Templates inherit base theme with collection overrides. Validate tokens and preview actual PDF. Dependency graph distinguishes substantive content from presentation; changes to templates that alter meaning require review. Automation triggers manual, publish, review due and scheduled CLI; actions rebuild, register export, backup and local notifications. Idempotency keys, bounded retries, dry run and audit events. No background execution when machine is off.

## Security

Private source and output ACLs are managed externally; app cannot guarantee cloud permissions. Disable arbitrary scripts and remote asset fetch by default. Constrain Typst file access and HTML sanitisation, block traversal and unsafe symlinks, cap renderer resources. Logs are local operational history, not tamper-proof audit records.
