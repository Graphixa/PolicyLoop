# Phase 1 acceptance evidence

## P1-01 build checks

30 November 2026: standardised the three Rust crates with rustfmt, removed unused imports, simplified an optional watcher check and moved test modules after implementation items as required by Clippy. No dependencies added. CI enforces rustfmt and warning-free Clippy for core/format on Linux and desktop on Windows. Frontend lint uses the installed TypeScript compiler with unused-local and unused-parameter checks.

Windows verification passed 21 core tests, eleven format tests, frontend lint and Clippy for all three manifests. Formatting checks passed for all three manifests. Typed IPC remains open.

## P1-01 typed IPC

All 19 existing Tauri commands now have central TypeScript argument/result contracts in `src/ipc.ts`. Both workspace and collection panels use inferred results instead of caller-selected generic return types. The wrapper passes directly to Tauri without changing payloads or swallowing native errors. Compile-only negative checks reject unknown commands, missing save hashes, invalid revision-number types and incorrect result assignments. No dependency or runtime protocol change was needed.

Frontend lint, all 65 frontend tests and the production build passed. Native command implementations and their earlier Windows runtime evidence remain unchanged. Cross-platform CI for the new foundation gates remains outstanding.
