# Current implementation and evidence

Updated 8 December 2026. Baseline: main `75e532f53a9ef679994efe4c8ae90ce9e8d8622d`; changes on `recovery/policy-journey` are identified below. This is implementation and automated evidence, not native desktop acceptance.

| Area | Baseline and recovery work | Remaining acceptance |
| --- | --- | --- |
| Application | Home, Library, Published, Review dates, Settings and document tabs already exist under src/app; legacy shell retired by ADR-018 | Real Windows UI + IPC journey, keyboard and screen reader |
| Storage | Rust core, ordinary Markdown/YAML files and durable governance/publication records; direct bounded library scans and interval refresh | Real filesystem failure/race scenarios; no distributed locking claims |
| Dependencies | Recovery change resolves captured components/images before preview and approval preflight; approved output uses immutable pins | Native Windows image/include journey; full pixel decoding is not claimed |
| Editor | Recovery change uses a Markdown lexer for capability checks, accepts ordinary punctuation and multiline plain-text paste; native multi-paragraph list items added | Visual table/image editing; paragraph after nested sublist remains rejected; existing no-op byte preservation and exact-source entry checks remain |
| Governance | Explicit review, candidate and final approval; dependency changes between capture and approval rejected | Full user-story acceptance; review is local workflow, not independent sign-off |
| Publishing | Typst discovery, HTML/PDF profiles, PDF enabling migration and private draft PDF already implemented (ADR-016–018) | Native resource-dir discovery, file picker/config persistence, Windows PDF click-through |
| Output/portability | Recovery regression covers approved-only rebrand, staff-file restoration and backup/verify/restore with assets/history | Full register fields, document references, layout/branding and clean-machine restore acceptance |

## Baseline evidence and reconciliation

[Main CI run 47959095646](https://github.com/Graphixa/PolicyLoop/actions/runs/47959095646) succeeded on `75e532f`. Its frontend job tests/builds; native jobs test core/format; desktop builds the frontend and checks the Tauri manifest. It does not exercise the Windows window or run native Tauri tests. The job named format is not a Rust formatting check.

PR #1 is merged. Its superseded prototypes, SQLite cache and legacy panels must not be restored. PR #2 is a documentation proposal based on `7786d99` and cannot merge cleanly. This branch preserves its useful documentation ownership, status vocabulary and durable-record clarification against current main. Keep DESIGN.md frontmatter and current ADR-017/018 evidence.

## Recovery evidence

See [8 December verification](acceptance/2026-12-08-recovery.md) for commands and outcomes. This change does not close M1–M6 or approve production use. The Windows acceptance procedure and user-story coverage remain explicit pending work.
