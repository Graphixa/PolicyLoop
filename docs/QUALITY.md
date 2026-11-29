# Quality and release criteria

## Test layers

Rust unit tests for schema, state transitions, hashes, path validation and dependency graph. Integration tests use temporary workspaces and fault-injected filesystem/render adapters. Frontend tests cover editor commands, metadata and diagnostics. End-to-end tests exercise create → edit → approve → publish → rebrand → restore. Use golden semantic trees and PDF text/layout checks; do not require byte-identical PDFs across renderer/font versions.

## Mandatory regressions

- Markdown round trip: nested lists, tables, Unicode, escaping, frontmatter, unknown blocks, invalid input.
- Approved revision isolation: new draft and changed shared clause cannot leak into theme rebuild.
- Publication failure: renderer error, disk full, locked destination, interrupted journal, partial batch; prior output retained or recoverable.
- Filesystem: traversal, symlinks, overlapping roots, duplicate IDs, case-insensitive collisions, external changes and concurrent local instances.
- Security: unsafe HTML, remote assets, untrusted templates, imported automation, resource exhaustion.
- Portability: open source in plain editor, delete/rebuild index, offline CLI, restore backup on clean Windows machine.

## CI and definition of done

Once scaffolded: cargo fmt --check, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace, frontend lint/typecheck/test/build using pinned package manager, Windows packaging smoke test. Exact scripts documented after phase 0. CI must not use real policies or credentials.

Release requires all mandatory user stories verified, documented known limitations, no critical data loss/security issues, dependency licence review, offline installer, checksum, backup and migration instructions. Measure 250-document indexing and batch build on recorded hardware; establish thresholds after spike rather than inventing guarantees. Local publish does not certify remote sync or compliance.
