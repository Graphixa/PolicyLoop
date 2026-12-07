# Release notes — pre-1.0

PolicyLoop is not tagged 1.0.0 until the gates in [RELEASE_READINESS.md](RELEASE_READINESS.md) and [QUALITY.md](QUALITY.md) pass.

See [STATUS.md](STATUS.md) for the reviewed capability baseline and known approval/editor blockers. The list below records implementation, not completed user journeys.

## Current tree (2026-12-01)

- Local desktop (Tauri), CLI (`policyloop`), rich Markdown format adapter, governance and publication journals.
- Phase 0 pins, ADR-009 (`pulldown-cmark` + Typst CLI), licence inventory script and setup docs.
- Loose-list native parse/render; phase-bound linked-move resume; visual code/link controls; GIF frame resource limits; working-component reference picker; candidate status IPC.
- Windows MSI packaging path exercised: Typst 0.13.1 bundled under install `renderer\`; online install + GUI launch evidenced; MSI SHA-256 recorded in [RELEASE_READINESS.md](RELEASE_READINESS.md).

## Known limitations

- Typst is supplied to the release script at build time; binaries are not committed to Git.
- Installer signing and clean-machine **offline** install proof remain open (online install succeeded).
- Real crash/disk-full hardware sims remain external blockers.
- Visual editor does not round-trip loose lists (native/source still do). Multi-paragraph list items, Mermaid and advanced tables stay rejected.
- Optional Pandoc DOCX import is review-only and not sandboxed by the OS.

## Upgrade / migration

Schema version 1 only. Cross-version migration is intentionally absent. Backup before experimenting; see [BACKUP_RESTORE.md](BACKUP_RESTORE.md).

