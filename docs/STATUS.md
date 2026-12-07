# Current implementation and evidence

Reviewed 8 December 2026 against main 7786d99951f59c9c144ef5b1d268653ee793bd19 (1 December). This is a dated code/CI baseline, not desktop acceptance. Update it when implementation or evidence changes.

## Implemented and incomplete

| Area | Observed implementation | Remaining gap |
| --- | --- | --- |
| Workspace/library | Separate roots, writer lock, expected-hash writes, collections, search, watcher/index | Main index lives inside source; desktop/path/race acceptance incomplete |
| Editor | Source, narrow visual mode, metadata strings, opt-in autosave, source builders | Normal punctuation/multiline paste restricted; no integrated visual tables/images/alerts |
| Governance | Checkpoints, review, immutable candidate/approval and pinned dependencies | approval.rs validates raw source before supplying image assets or expanding includes |
| Preview | HTML/Typst/PDF paths | render.rs draft path supplies no assets/expansion; approved path resolves pins |
| Publication | Plans, stage/archive/readiness, first commit, replacement and recovery | Manual transaction UI; repeated compilation; incomplete real interruption/disk-full acceptance |
| Review/register | Working/published reports and basic CSV | CSV lacks publication/review fields; inactive approval can break published review lookup while staff files remain |
| Branding | Basic tokens, inheritance, templates and profiles | Logo/font/page layout spike is not a completed production configuration journey |
| Import/backup | Optional Pandoc review, export/verify/restore and interruption inspection | OS sandboxing, conversion fidelity and full recovery acceptance outstanding |

Sources: crates/core/src/{approval,render,publication,review_dates,register,index,theme}.rs, crates/format/src/rich.rs and src/*Panel.tsx. See [format matrix](DOCUMENT_FORMAT.md) for syntax-specific stages.

Image/include blockers are code-traced findings requiring targeted runtime regression tests; they were not reproduced in a Windows session. Neither authoring controls nor isolated renderer tests establish a working complete journey.

## Recorded automated evidence

[Main CI run 46655077160](https://github.com/Graphixa/PolicyLoop/actions/runs/46655077160) succeeded on the reviewed commit: 111 frontend tests; Linux core 86 unit, 3 CLI and 1 integration test; Windows core 83 unit, 3 CLI and 1 integration test; Linux format 43 tests. Frontend builds and Windows desktop compile check succeeded.

These results were inspected in GitHub logs during the review, not rerun for this documentation change. PDF runtime tests may return early without their required executable; a passed count does not prove PDF integration executed. The approved-PDF test checks a specific Program Files path. Typst spike compilation is separate from the application pipeline.

Main CI currently uses npm install and unlocked Cargo commands. It does not enforce all formatting/lint gates described in older notes. See QUALITY.md.

## Branch reconciliation

[Draft PR #1](https://github.com/Graphixa/PolicyLoop/pull/1), head c39e587a07df2c7657c4fd356e64a97ef73db09c, remains separate. The reviewed comparison was 35 commits ahead/9 behind main. It contains useful typed IPC, recovery/cache work and broader format experiments. Its latest inspected run 46593266669 failed Rust formatting checks; frontend succeeded. Reconcile rather than claiming those changes are merged or blindly replacing main.

## Release state

Pre-alpha; no 1.0 acceptance. A Windows MSI online install/GUI launch and bundled Typst identity were recorded on 1 December. Offline clean-machine installation, signing, complete user-story execution, licence review and real failure scenarios remain outstanding. RELEASE_READINESS.md owns the packaging evidence.

Historical checkboxes and “verification pending” notes are retained in the archive. They do not close current milestones.
