# Verification contract

Use synthetic data only. Report implementation, automated verification, desktop validation and acceptance separately; see [status vocabulary](README.md).

## Commands and current CI

Run the manifest-scoped commands in [SETUP.md](SETUP.md). There is no root Cargo workspace. Main CI builds/tests frontend, tests core on Linux/Windows, tests format on Linux, checks the Windows desktop, and exercises Typst spike PDFs.

Main currently uses npm install and unlocked Cargo commands and omits formatting/Clippy gates. This is a coverage/reproducibility gap, not the target standard. PR #1 contains stronger checks requiring reconciliation.

Documentation-only changes require relative-link checks, command/manifest consistency, no unintended code changes, and review of conflicting claims. Do not claim application tests reran when they did not.

## Behavioural checks

| Contract | Required regression |
| --- | --- |
| Format preservation | Shared native/editor semantic fixtures; punctuation, multiline paste, metadata, CRLF, nested blocks, unsupported source |
| Approval isolation | Images/includes resolved before approval; pinned content unaffected by later drafts or shared-clause changes |
| Publication | Exact previewed output; prior bytes retained/recoverable; interruption, collisions, missing files and partial batches |
| Filesystem | Traversal, symlinks/junctions, duplicate IDs, case collisions, stale hashes, competing local instances |
| Recovery | Real process termination plus controlled fault injection; disk-full and read-only output on Windows |
| Portability | External source readability, index deletion/rebuild, clean restore and explicit interchange losses |
| UI | Create/edit/review/approve/publish/rebrand/restore in actual desktop; keyboard, focus and announcements |
| Performance | 250-document scan/build on recorded hardware with measured thresholds before release |

Core measurement: cargo test --manifest-path crates/core/Cargo.toml --test library_baseline -- --nocapture.
Synthetic publication scenario: cargo test --manifest-path crates/core/Cargo.toml approved_only_publication_resumes_without_replacing_matching_files.

## PDF evidence

Provision the trusted renderer explicitly for required application integration tests and fail the required job when unavailable. Tests that return early are not executed coverage. Main's approved-PDF test depends on an installed Program Files path and is not established by the separate Typst spike job.

Check semantic content, page geometry, repeated headers, fonts and layout. Do not demand byte-identical PDFs across renderer/font versions. Preserve exact published bytes in archives. Current provenance checks recompile and compare bytes within a build path; planned improvements are in ARCHITECTURE.md.

## Completion and release

For behavioural changes, record command, commit, platform, outcome and remaining gaps. A targeted regression passing does not accept an entire journey. Keep failures visible and run checks appropriate to the change.

Release requires all mandatory user stories, no unresolved critical data-loss/security defects, offline installer acceptance, licence review, verified backup/restore, accessibility/performance evidence and documented limitations. RELEASE_READINESS.md owns packaging and installation evidence; historical progress records do not replace those gates.

