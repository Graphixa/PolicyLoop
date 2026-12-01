# Release notes — pre-1.0

PolicyLoop is not tagged 1.0.0 until the gates in [RELEASE_READINESS.md](RELEASE_READINESS.md) and [QUALITY.md](QUALITY.md) pass.

## Current tree (2026-12-01)

- Local desktop (Tauri), CLI (`policyloop`), rich Markdown format adapter, governance and publication journals.
- Phase 0 pins, ADR-009 (`pulldown-cmark` + Typst CLI), licence inventory script and setup docs.
- Loose-list native parse/render; phase-bound linked-move resume; visual code/link controls; GIF frame resource limits; working-component reference picker; candidate status IPC.

## Known limitations

- Offline Typst binary must be supplied to the Windows release script; binaries are not committed.
- Installer signing, clean-machine offline proof, and real crash/disk-full hardware sims remain external blockers.
- Visual editor does not round-trip loose lists (native/source still do). Multi-paragraph list items, Mermaid and advanced tables stay rejected.
- Optional Pandoc DOCX import is review-only and not sandboxed by the OS.

## Upgrade / migration

Schema version 1 only. Cross-version migration is intentionally absent. Backup before experimenting; see [BACKUP_RESTORE.md](BACKUP_RESTORE.md).
