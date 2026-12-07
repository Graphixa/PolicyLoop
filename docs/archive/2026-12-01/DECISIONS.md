> HISTORICAL SNAPSHOT — superseded guidance from main 7786d99. Evidence only; do not follow old instructions. See ../../README.md for current ownership.

# Architecture decision log

## Accepted product decisions

- ADR-001: local-first single-author application; ordinary folders, no mandatory server.
- ADR-002: Markdown authoritative, YAML metadata, JSON transient, SQLite rebuildable.
- ADR-003: Tauri 2/Rust/React/TypeScript/Tiptap; Typst PDF and HTML/CSS digital output.
- ADR-004: central design tokens and templates; separate content and presentation versions.
- ADR-005: private source and separate staff publication root; external cloud ACLs.
- ADR-006: CrabMark deferred; format adapter and migration boundary now.
- ADR-007: approved snapshots immutable; substantive dependencies pinned; explicit approval.
- ADR-009 (2026-12-01): native Markdown via `pulldown-cmark` in `policyloop-format` with a separate TypeScript rich semantic projection for the editor; PDF via **trusted Typst CLI** (bundled or explicit path), not an in-process Typst library. Exact versions are those pinned in `rust-toolchain.toml`, `package.json` engines/`packageManager`, and committed lockfiles (`package-lock.json`, `crates/core/Cargo.lock`, `src-tauri/Cargo.lock`). Alternatives rejected: comrak dual-parser bake-off (cost without product gain once fixtures exist), Typst-as-library (distribution and ABI risk). Consequence: renderer distribution and identity checks are packaging concerns (`scripts/build-windows-release.ps1`, `bundled_typst`). Evidence: format crate + CI Typst theme rebuild (run 46261075641).

## Proposed decisions requiring validation

- ADR-008: Windows-first release; cross-platform architecture without unsupported platform promises.
- ADR-010: exact extension grammar, advanced table support and Mermaid scope (P0/P2).
- ADR-011: publication journal semantics and platform-specific replacement (P1/P4).
- ADR-012: optional Pandoc distribution/licence approach (P5).
- ADR-013: exact release installer/signing and performance targets (P6).

Record date, status, context, alternatives, decision, consequences and evidence for each resolved ADR. Do not silently change accepted decisions.

