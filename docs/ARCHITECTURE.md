# Architecture and technology stack

## Stack

| Layer | Choice |
|---|---|
| Desktop | Tauri 2, Windows-first |
| Core | Rust, Cargo workspace, Serde |
| UI | React, TypeScript, CSS design tokens |
| Editor | Tiptap/ProseMirror open-source extensions |
| Source | CommonMark + GFM + controlled extensions, YAML frontmatter |
| Parser | `pulldown-cmark` (Rust) + Tiptap Markdown |
| Rendering | Typst for PDF; semantic HTML + CSS |
| Theme | YAML design tokens, shared assets, Typst layouts |
| Index | Bounded direct filesystem scan (disposable; no SQLite cache) |
| Monitoring | Explicit and interval library refresh (no filesystem watcher) |
| CLI | Native argument dispatch (`policyloop` binary) |
| Diagnostics | Structured typed errors (`io::Error` / `Result`) |
| Import | Optional Pandoc executable, no core dependency |
| Storage | Ordinary filesystem, no server |

Pin compatible versions after proof of concept; do not assume commercial editor features are available. Evaluate Typst library vs bundled CLI; prefer simplest reliable offline integration.

## Boundaries

Proposed layout: crates/core (domain, schema, lifecycle), crates/format (parse/serialise), crates/publish (render, dependencies, journal), crates/cli, src-tauri (IPC), src (React/editor), tests/fixtures. Start with fewer crates if useful; boundaries matter more than crate count. Tauri commands validate inputs and scope paths; CLI shares the same core. No duplicated lifecycle rules in UI.

Markdown → format adapter → typed semantic tree → resolve dependencies → render Typst/HTML. Editor JSON maps to/from the same semantic model. Parser parity is tested; headless publishing must not require a running WebView. Unknown constructs preserved or editing blocked with diagnostics.

## Workspace layout

    workspace.yaml
    content/policies/example.md
    collections/policies.yaml
    components/
    themes/corporate/theme.yaml
    themes/corporate/styles.css
    layouts/policy.typ
    assets/
    automations/
    history/<document-id>/<revision-id>/
    publications/manifests/
    publications/archives/
    .policyloop/journal/

Staff output is a separate configured root, not a child of private source. Temporary render files live outside synced workspace. Use stable IDs independent of paths; reject duplicate IDs. Relative references resolve within authorised roots.

## Persistence and publication

Use local workspace lock, compare source hash before writes, same-directory temp files and platform-appropriate safe replacement. Preserve recovery copies. Cloud folders are not transactional; prohibit concurrent writers across devices. Detect external changes and offer reload or save copy. Snapshot approved source, resolved substantive components, assets and metadata. Record content revision, theme/layout hashes, renderer version, fonts, build ID, output hashes and timestamps in manifest. Archive exact outputs. Build into staging, validate, journal, replace output, then commit manifest; recover interrupted steps idempotently. Batch is per-document atomic where filesystem permits, not globally atomic; report partial success. Stable filenames do not guarantee stable Drive links.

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

Recovery dispatch by `kind` (call `bundled_typst() -> string` when resolving `renderer: string | null`; if unavailable, pass `null` for HTML-only transactions):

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

## Theme and automation

YAML tokens control typography, colour, spacing, page layout, logo and table/callout styling. Templates inherit base theme with collection overrides. Validate tokens and preview actual PDF. Dependency graph distinguishes substantive content from presentation; changes to templates that alter meaning require review. Automation triggers manual, publish, review due and scheduled CLI; actions rebuild, register export, backup and local notifications. Idempotency keys, bounded retries, dry run and audit events. No background execution when machine is off.

## Security

Private source and output ACLs are managed externally; app cannot guarantee cloud permissions. Disable arbitrary scripts and remote asset fetch by default. Constrain Typst file access and HTML sanitisation, block traversal and unsafe symlinks, cap renderer resources. Logs are local operational history, not tamper-proof audit records.
