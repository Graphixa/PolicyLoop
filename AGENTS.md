# PolicyLoop contributor instructions

## Start with the requested task

Follow the user's requested scope. When no task is specified, choose the earliest unblocked item in [the roadmap](docs/ROADMAP.md). Inspect the affected code and tests before editing; documentation is not proof that a capability works.

Read [README](README.md) and [documentation ownership](docs/README.md), then use this routing table.

| Task | Read |
| --- | --- |
| Product or lifecycle | [Product](docs/PRODUCT.md), [user stories](user_stories.md) |
| Architecture or persistence | [Architecture](docs/ARCHITECTURE.md), [decisions](docs/DECISIONS.md) |
| Parsing, editor or export | [Format contract](docs/DOCUMENT_FORMAT.md), shared fixtures in tests/fixtures |
| UI or interaction | [Interaction design](docs/DESIGN.md), affected panels; [visual reference](docs/design/VISUAL_REFERENCE.md) for styling |
| Setup, verification or release | [Setup](docs/SETUP.md), [quality](docs/QUALITY.md), [release readiness](docs/RELEASE_READINESS.md) |

[Current status](docs/STATUS.md) records the reviewed baseline and known gaps. Historical files under docs/archive are evidence only; do not follow their old next-action instructions.

## Preserve these invariants

- Markdown is authoritative for document content; editor JSON and search indexes are derived. Approval, history and publication records are durable data, including records encoded as JSON.
- Never silently discard unsupported syntax, metadata, assets or external edits. Preserve unsupported content or block the affected operation with an actionable diagnostic.
- One active author/publisher per workspace. Local locks do not provide distributed exclusion.
- Publish approved snapshots only. Never mutate them; presentation rebuilds retain pinned substantive dependencies and exclude newer drafts.
- Keep private source separate from staff output. Reject overlapping roots, traversal and symlink escapes; keep drafts, history and secrets private.
- Preserve prior output on render failure; journal publication changes and retain recoverable evidence.
- No mandatory server, telemetry, cloud API, proprietary editor extension or Office installation. Treat imported files, templates and automation as untrusted; no arbitrary execution by default.
- Use synthetic data and Australian English. Never commit credentials or real clinic/patient documents.

## Implement and verify

Rust owns filesystem, validation, governance and publication. Keep domain logic independent of Tauri; React/Tiptap owns presentation and editing. Prefer a small complete user journey over speculative scaffolding. Bound inputs, version durable schemas, and check dependency licences against GPL-3.0. Do not change the licence or add paid dependencies without maintainer approval.

Use the actual manifest-scoped commands in SETUP.md; there is no root Cargo workspace. Run relevant checks and record commands, outcomes and any unavailable tools. Add regression coverage for behavioural changes; documentation-only work needs link, consistency and scope checks rather than application tests.

When contracts change, update the owning document and relevant fixtures. Do not claim implementation, passing tests or desktop acceptance without evidence. If the requested behaviour genuinely conflicts with an invariant or accepted decision, explain the conflict and obtain the missing product decision; historical notes alone do not require stopping.

Report the result, validation, material limitations and remaining acceptance work. Link the relevant roadmap item when applicable; do not mark a milestone complete from implementation alone.

