# Architecture decision log

## Accepted product decisions

- ADR-001: local-first single-author application; ordinary folders, no mandatory server.
- ADR-002: Markdown authoritative, YAML metadata, JSON transient, SQLite rebuildable.
- ADR-003: Tauri 2/Rust/React/TypeScript/Tiptap; Typst PDF and HTML/CSS digital output.
- ADR-004: central design tokens and templates; separate content and presentation versions.
- ADR-005: private source and separate staff publication root; external cloud ACLs.
- ADR-006: CrabMark deferred; format adapter and migration boundary now.
- ADR-007: approved snapshots immutable; substantive dependencies pinned; explicit approval.

## Proposed decisions requiring validation

- ADR-008: Windows-first release; cross-platform architecture without unsupported platform promises.
- ADR-009: parser and editor codec choice, Typst library vs CLI, exact dependency versions (P0).
- ADR-010: exact extension grammar, advanced table support and Mermaid scope (P0/P2).
- ADR-011: publication journal semantics and platform-specific replacement (P1/P4).
- ADR-012: optional Pandoc distribution/licence approach (P5).
- ADR-013: exact release installer/signing and performance targets (P6).

Record date, status, context, alternatives, decision, consequences and evidence for each resolved ADR. Do not silently change accepted decisions.
