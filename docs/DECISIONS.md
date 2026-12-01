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
- ADR-009: production parser and editor codec, and renderer packaging (see spike decisions below).
- ADR-010: exact extension grammar, advanced table support and Mermaid scope (P0/P2).
- ADR-011: publication journal semantics and platform-specific replacement (P1/P4).
- ADR-012: optional Pandoc distribution/licence approach (P5).
- ADR-013: exact release installer/signing and performance targets (P6).

Record date, status, context, alternatives, decision, consequences and evidence for each resolved ADR. Do not silently change accepted decisions.

## ADR-009 Phase 0 parser and renderer paths

**30 November 2026. Accepted for the Phase 0 spike.** Keep pulldown-cmark 0.13.6 as the native adapter and Tiptap Markdown 3.7.0 as the editor codec. The locked `policyloop-format` CLI emits the typed document as JSON for Typst CLI 0.13.1. Typst imports local JSON as data through the shared layout. Keep the production conformance and packaging decisions open.

An isolated Rust 1.92.0 comparison ran Comrak 1.2.0 with default crate features disabled and its table, strikethrough, task-list and footnote options enabled. It also ran markdown-rs (`markdown` 1.0.0) with GFM enabled. Both trees matched the headings, heading levels and text in all seven shared editor fixtures, including CRLF and Unicode. Both exposed tables, hard breaks and task items. Comrak omitted an unused reference definition from its AST, and markdown-rs exposed it as a `Definition` node. Both treated the tested heading attribute and reserved directive as text. The current pulldown-cmark adapter explicitly checks reference definitions, enables heading attribute detection and reserves directive syntax. Keeping it preserves the tested guard without adding a parser dependency.

The Windows renderer comparison fed the same two native JSON documents to the shared layout via a JSON file and via generated Typst dictionaries. Both routes produced identical rasterised pages for both documents. JSON keeps policy text as data and avoids a Typst string-escaping layer. The subprocess also keeps the renderer separate from Tauri. These decisions cover the spike's paragraph and heading subset and the synthetic semantic table fixture. The full dialect and safe publication boundaries require further tests.
