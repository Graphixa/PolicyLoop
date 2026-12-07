# Architecture

Baseline: main at 7786d99951f59c9c144ef5b1d268653ee793bd19 (1 December 2026). See [status](STATUS.md) for gaps and [decisions](DECISIONS.md) before changing accepted boundaries.

## Implemented structure

| Layer | Implementation |
| --- | --- |
| Desktop | Tauri 2; Windows-first packaging |
| UI/editor | React, TypeScript, Tiptap/ProseMirror and plain CSS |
| Domain | crates/core: workspace, guarded writes, revisions, approval, dependencies, publication, recovery, import and backup |
| Format | crates/format: pulldown-cmark adapters, semantic models, HTML and generated Typst |
| Desktop boundary | src-tauri/src/main.rs: commands and a mutex-protected workspace session |
| CLI | crates/core/src/bin/policyloop.rs; shares core operations |
| PDF | Trusted local Typst CLI, bundled for the experimental Windows release |
| Index | Disposable SQLite projection with native watcher invalidation and periodic rescans |
| Source | UTF-8 Markdown, YAML metadata and ordinary asset/configuration files |

The repository has three independent Cargo manifests, not a root Cargo workspace. Tailwind/shadcn are not installed. Current native strict/rich models and TypeScript editor projections differ; full editor/native parity is not established.

## Authority and persistence

Document content is authoritative in Markdown. Approved candidates freeze source, metadata and substantive dependency bytes/hashes. Approval and publication records, histories and exact output archives are durable. Editor JSON and SQLite are derived and must be rebuildable.

Private source contains workspace.yaml, content/, collections/, components/, themes/, assets/, automations/, history/, publications/ and .policyloop/ operational records. Consult workspace.rs for the exact created layout. Staff output is a separate root outside private source. IDs remain stable across paths.

Main currently stores the index at .policyloop/index.sqlite inside private source. Moving it to local app cache outside synced roots is planned; draft PR #1 contains a candidate implementation. Do not describe that branch behaviour as merged.

Guarded writes compare expected hashes, stage temporary files and retain recovery records. The local cooperative writer lock does not exclude another device or a hostile process. External permissions and synchronisation are outside the app's control.

## Rendering and publication

Approved preview expands captured components/assets before rendering. Draft preview and approval preflight currently differ and have image/include blockers recorded in STATUS. The intended common pipeline is source snapshot → dependency resolution → semantic model → HTML/Typst → validated output.

Publication uses private plans, staging, archives, readiness checks and explicit staff writes. Replacement, changed-set lifecycle and recovery paths exist; their presence does not establish full crash/disk-full acceptance. Publication is not a globally atomic cloud transaction. Preserve exact old output and surface partial completion.

PDF planning, staging and provenance verification currently compile repeatedly. Renderer identity currently hashes path, file length and version output rather than binary bytes. These are implementation limitations requiring investigation, not desired long-term contracts.

## Planned improvements

These proposals require implementation and evidence; they do not change existing storage schemas:

- One dependency-resolution and rendering pipeline for working and approved snapshots.
- A versioned shared semantic contract and explicit source-preservation strategy.
- Application services for user intentions such as review, approve, preview, publish and recover; the UI should not orchestrate transaction primitives.
- A document summary combining working, review, approval and current-distribution states with allowed actions.
- Bounded background jobs, progress and safe cancellation for rendering/conversion; avoid holding the session mutex across all expensive work.
- Freeze presentation inputs, preview a verified build and distribute those same archived bytes.

Keep domain rules shared by CLI and desktop. Refactor by responsibility before adding more crates or a universal plugin system.

## Security boundary

Treat content and imports as untrusted. Escape generated output; do not evaluate raw content as scripts or Typst. Constrain paths, assets and resource use. Pandoc remains optional and is not OS-sandboxed. Local records are operational history, not authenticated signatures or tamper-proof audit records.

