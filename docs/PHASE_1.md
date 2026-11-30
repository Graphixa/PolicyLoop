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

P1-01 closes with successful CI 46341626006 at 9bb9027, covering Linux frontend/format and Windows desktop checks with the central typed command contract.

## P1-03 guarded recovery resolution

Recovery records can now be previewed and explicitly restored through typed desktop commands. Restoration verifies both the previewed record hash and the current draft hash, validates collection metadata and stable identity, and uses the existing managed write path to retain the overwritten draft in a new recovery record. Missing current documents cannot be overwritten. Original records and published outputs remain unchanged.

Journal creation now stages `.tmp` files and exposes `.yaml` only after the complete record has been synced. Inspection ignores incomplete temporary records and reports corrupt records individually instead of hiding healthy recovery records. The native regression models restart after replacement and interruption before replacement, stale external changes, changed record bytes and retained history. The mounted React regression exercises preview, native conflict rejection without editor replacement, and successful restoration.

All 24 Windows core tests, 66 frontend tests, frontend lint/build, and strict core/desktop Clippy passed. This models interrupted states; actual process-kill, disk-full and Windows WebView recovery acceptance remain open, so P1-03 is not yet complete.

## P1-02 filesystem acceptance

A native Windows regression creates actual NTFS junctions without requiring symbolic-link privileges. A source alias is rejected as an overlapping output root. A content junction pointing outside the workspace cannot be read or used to create a file, and external bytes remain unchanged. The targeted regression and strict Clippy passed. Combined with existing traversal, canonical root, no-clobber initialisation, offline reopening and unsupported-schema tests, this closes US-01/P1-02. Schema 1 is unchanged; no older supported workspace needs conversion. These checks do not claim atomic isolation from a hostile local process replacing directories between filesystem calls; adversarial race and release hardening remain P6 work.

## P1-03 process termination

The recovery suite now launches a real writer subprocess, waits for a ready marker and forcibly terminates it at two stable boundaries: after syncing a recovery record but before replacement, and after completing the replacement. In both cases a new process session can acquire the writer lock, read the expected draft bytes and classify the exact expected number of retained records. Published bytes remain unchanged. The Windows targeted regression and strict Clippy passed. The ignored helper test is invoked explicitly by this regression, not skipped coverage. This does not simulate power loss during rename or full-disk errors; those remain release failure-injection work.

## P1-04 persistent index and watcher

Desktop sessions now store the SQLite projection in Tauri's local app-cache directory, keyed by the canonical workspace path hash. Core validation rejects a cache root overlapping either private source or publication output. Startup validates the SQLite file and recreates corrupt derived data. The first scan always reconciles against authoritative Markdown; the index schema is recreated transactionally during rebuild. Native watcher events and the existing periodic fallback invalidate cached entries.

The Windows regression proves an actual watcher receives an external edit, checks the stored SQLite title after closing the cache, deletes and corrupts the cache in separate reopen cycles, and verifies intact source/output. All 27 core tests passed, with the subprocess helper invoked by its parent regression; frontend recovery CI 46342492825/46342497883 is also green. Strict core and desktop Clippy passed. Together with the existing collection, metadata and stable-ID regressions, this closes P1-04. Search and document organisation UI remain P1-05.
