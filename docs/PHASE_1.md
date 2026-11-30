# Phase 1 acceptance evidence

## P1-01 build checks

30 November 2026: standardised the three Rust crates with rustfmt, removed unused imports, simplified an optional watcher check and moved test modules after implementation items as required by Clippy. No dependencies added. CI enforces rustfmt and warning-free Clippy for core/format on Linux and desktop on Windows. Frontend lint uses the installed TypeScript compiler with unused-local and unused-parameter checks.

Windows verification passed 21 core tests, eleven format tests, frontend lint and Clippy for all three manifests. Formatting checks passed for all three manifests. Typed IPC remains open.

## P1-01 typed IPC

All 19 existing Tauri commands now have central TypeScript argument/result contracts in `src/ipc.ts`. Both workspace and collection panels use inferred results instead of caller-selected generic return types. The wrapper passes directly to Tauri without changing payloads or swallowing native errors. Compile-only negative checks reject unknown commands, missing save hashes, invalid revision-number types and incorrect result assignments. No dependency or runtime protocol change was needed.

Frontend lint, all 65 frontend tests and the production build passed. Native command implementations and their earlier Windows runtime evidence remain unchanged. Cross-platform CI for the new foundation gates remains outstanding.

## P1-02 portable document paths

One shared component validator now rejects Windows device names (including numbered and superscript COM/LPT forms), alternate streams, wildcard/control characters and trailing dots/spaces for both document reads and creates. This prevents Linux-created workspace names from becoming special devices or ambiguous paths on Windows. The creation regression covers eight additional invalid forms. A Windows-only regression verifies that differently cased aliases of equal or nested roots are rejected by the existing canonicalisation. All 22 Windows core tests and strict Clippy passed. Migration and broader path/race acceptance remain open.

## P1-02 schema compatibility

Schema 1 is the first supported workspace format, so reopening it requires no conversion. There is no supported schema 0 to migrate. Versions 0, 2 and u32::MAX fail without modifying the manifest, draft, published bytes or journal. An incomplete initialisation marker also blocks opening and remains available for recovery inspection. The added regression and all 23 Windows core tests passed, along with strict Clippy. Any future schema change must supply a version-specific, backup-preserving migration before that version is enabled. Broader filesystem acceptance remains open.

The same portable component check now also protects collection identifiers and dependency paths. The collection creation regression rejects `AUX`, and all 23 Windows core tests and strict Clippy still pass. Foundation CI 46341442632 and 46341448250 passed on Linux and Windows.
