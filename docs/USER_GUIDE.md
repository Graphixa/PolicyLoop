# User guide (pre-1.0)

Australian English. Use synthetic documents until release acceptance is complete.

Current capabilities and blockers are maintained in [STATUS.md](STATUS.md) and [DOCUMENT_FORMAT.md](DOCUMENT_FORMAT.md). The simplified workflow in DESIGN.md is a target, not the current interface.

## Start here

1. Install using the pinned setup in [SETUP.md](SETUP.md) (developers) or a verified Windows MSI ([RELEASE_READINESS.md](RELEASE_READINESS.md)). The MSI may bundle Typst under `renderer\`; publication can select **Use bundled Typst**. Online install has been smoke-tested; treat unsigned builds as experimental.
2. Keep **private source** and **staff output** in separate folders. Staff need read-only access to output only.
3. Open or create a workspace in the desktop app, then author Markdown with the library, metadata, visual editor and source insert panels.

## Everyday authoring

- Create collections and managed drafts; required metadata is validated before save.
- Prefer source mode for unsupported syntax. Visual mode admits a guarded subset (marks, links, code, tight lists).
- Source controls can insert tables, assets and component references. Images/includes currently have draft-preview and new-approval blockers; do not rely on them for a complete publish journey. Tables/images/alerts also prevent visual entry in main. See the format matrix.
- Autosave is optional; external edits are detected by hash and require explicit reconciliation.

## Governance

- Checkpoint → request review → return for changes or capture/approve a candidate.
- Candidate withdrawal/supersession does not remove staff files. A currently distributed candidate made inactive can also make the published-review report fail. Inspect distribution state separately; see STATUS.md. Approval does **not** publish staff files.

## Publishing

- Stage approved revisions only, seal, archive, mark ready, then commit or resume. See [DESKTOP_WORKFLOW.md](DESKTOP_WORKFLOW.md).
- Theme-only rebuilds use approved content and pinned dependencies.

## Further reading

- [CONFIGURATION.md](CONFIGURATION.md) — themes, templates, profiles, CLI
- [BACKUP_RESTORE.md](BACKUP_RESTORE.md) — export, verify, restore
- [DOCUMENT_FORMAT.md](DOCUMENT_FORMAT.md) — syntax and loss matrix
- [SCHEDULING.md](SCHEDULING.md) — OS scheduling for reminders (no always-on agent)
- [RELEASE_NOTES.md](RELEASE_NOTES.md) — current release narrative

