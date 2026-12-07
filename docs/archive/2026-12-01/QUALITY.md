> HISTORICAL SNAPSHOT — superseded guidance from main 7786d99. Evidence only; do not follow old instructions. See ../../README.md for current ownership.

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

## Synthetic performance and resilience checks

Run `cargo test -p policyloop-core --test library_baseline -- --nocapture` from the repository root. Record hardware, OS, build profile, scan duration and stable-ID lookup duration. The fixture creates 250 synthetic documents in a temporary workspace and checks that staff output stays empty. This is a measurement harness, not an established performance threshold.

Run the document resilience tests to check that destination collisions and oversized replacement requests preserve original bytes. Actual disk exhaustion, process termination, read-only staff output and external sync races require separate controlled Windows tests. Never perform failure injection against a live workspace.

Keyboard acceptance: verify skip navigation, visible focus, logical tab order, editor entry/exit, confirmation cancellation and screen-reader announcements on Windows. Reduced-motion styling is implemented; assistive-technology acceptance remains pending.

## Synthetic publication acceptance scenario

The core test `approved_only_publication_resumes_without_replacing_matching_files` exercises two documents from checkpoint and review through approval, draft divergence, HTML planning, staging, archive, readiness, interrupted commitment and resume. It asserts that unapproved planning fails, staff output remains empty before commitment, a conflicting external artifact blocks resume without overwrite, and final HTML contains approved rather than later draft content.

Run from the Rust workspace with `cargo test -p policyloop-core approved_only_publication_resumes_without_replacing_matching_files`. Record actual results separately. This is controlled interruption, not a real process crash or PDF/Windows acceptance test.

