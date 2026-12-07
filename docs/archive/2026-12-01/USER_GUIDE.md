> HISTORICAL SNAPSHOT — superseded guidance from main 7786d99. Evidence only; do not follow old instructions. See ../../README.md for current ownership.

# User guide (pre-1.0)

Australian English. Use synthetic documents until release acceptance is complete.

## Start here

1. Install using the pinned setup in [SETUP.md](SETUP.md) (developers) or a verified Windows MSI ([RELEASE_READINESS.md](RELEASE_READINESS.md)). The MSI may bundle Typst under `renderer\`; publication can select **Use bundled Typst**. Online install has been smoke-tested; treat unsigned builds as experimental.
2. Keep **private source** and **staff output** in separate folders. Staff need read-only access to output only.
3. Open or create a workspace in the desktop app, then author Markdown with the library, metadata, visual editor and source insert panels.

## Everyday authoring

- Create collections and managed drafts; required metadata is validated before save.
- Prefer source mode for unsupported syntax. Visual mode admits a guarded subset (marks, links, code, tight lists).
- Insert tables, imported assets and `{{include:…}}` component references from the source insert panel. Scan working references before replacing a unique include.
- Autosave is optional; external edits are detected by hash and require explicit reconciliation.

## Governance

- Checkpoint → request review → return for changes or capture/approve a candidate.
- Withdraw or supersede candidates from the governance panel; use **Check candidate status** for withdrawal, supersession and approval read-back. Approval does **not** publish staff files.

## Publishing

- Stage approved revisions only, seal, archive, mark ready, then commit or resume. See [DESKTOP_WORKFLOW.md](DESKTOP_WORKFLOW.md).
- Theme-only rebuilds use approved content and pinned dependencies.

## Further reading

- [CONFIGURATION.md](CONFIGURATION.md) — themes, templates, profiles, CLI
- [BACKUP_RESTORE.md](BACKUP_RESTORE.md) — export, verify, restore
- [DOCUMENT_FORMAT.md](DOCUMENT_FORMAT.md) — syntax and loss matrix
- [SCHEDULING.md](SCHEDULING.md) — OS scheduling for reminders (no always-on agent)
- [RELEASE_NOTES.md](RELEASE_NOTES.md) — current release narrative

