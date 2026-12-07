> HISTORICAL SNAPSHOT — superseded guidance from main 7786d99. Evidence only; do not follow old instructions. See ../../README.md for current ownership.

# PolicyLoop — agent and developer instructions

Read README.md, docs/PRODUCT.md, docs/ARCHITECTURE.md, docs/DOCUMENT_FORMAT.md, user_stories.md, docs/ROADMAP.md and docs/QUALITY.md before implementation. Read docs/DECISIONS.md before changing architecture.

## Working protocol

1. Select the earliest unblocked roadmap task; state its ID, acceptance criteria and dependencies.
2. Inspect existing code and tests. Implement a small vertical slice, not speculative scaffolding.
3. Add regression tests, run relevant checks and report exact results and failures.
4. Update roadmap checkboxes only when acceptance criteria are demonstrated; record evidence and remaining blockers.
5. Update relevant docs and decision records when contracts change. Never claim a test passed if not run.

## Non-negotiable invariants

- Markdown is authoritative; JSON editor state and SQLite indexes are disposable.
- Never silently lose unsupported syntax, metadata, assets or external edits.
- One active author/publisher per workspace; no distributed locking claims.
- Never publish a draft or mutate an approved snapshot. Theme-only builds use approved content and pinned substantive dependencies.
- Separate private source and public output; reject overlapping paths and traversal/symlink escapes. Never publish drafts, history or secrets.
- Preserve prior published bytes on render failure; journal replacement and recover interrupted operations.
- No mandatory server, telemetry, cloud API, proprietary editor extension or Office dependency.
- Treat documents, templates and imported automation as untrusted; no arbitrary execution by default.
- Use Australian English in UI and documentation; code identifiers follow ecosystem conventions.

## Engineering

Rust owns filesystem, lifecycle, validation and publishing; React/Tiptap owns presentation and editing. Keep domain logic independent of Tauri. Use typed errors, bounded input, explicit schema versions, dependency injection for filesystem/render tests. Avoid unnecessary dependencies; check licences against repository licence. Pin toolchains and lockfiles. No real clinic or patient data in fixtures. Never add credentials. Do not change licence or introduce paid dependencies without maintainer approval.

## Completion

A task is done only with acceptance evidence, tests, documentation and no known silent data-loss path. Report files changed, commands run, risks and next task. If a requirement conflicts with an invariant, stop and record a decision request.

