# Delivery roadmap

Updated 8 December 2026. All milestones below are **planned / not accepted**. Existing implementation is recorded in [STATUS.md](STATUS.md); a milestone is complete only when all listed evidence is demonstrated.

This replaces the append-only Phase 0–6 progress log. Original P0–P6 identifiers and their evidence remain in [the historical roadmap](archive/2026-12-01/ROADMAP.md); US identifiers in user_stories.md remain stable.

| Order / ID | Deliverable and dependencies | Acceptance evidence | Legacy trace |
| --- | --- | --- | --- |
| M1 | Reconcile useful draft PR #1 work and establish one verified development baseline | Review branch differences; retain useful typed IPC/cache/recovery checks; run documented checks; reconcile decisions and capability matrix on resulting commit | P0, P1-01/03/04 |
| M2 | One dependency pipeline for working preview and frozen approval/publication; depends on M1 | Image, include and included-image journeys pass preview → review → approve → publish; missing/changed dependencies block safely; draft edits cannot leak | P2-01/03, P3, P4 |
| M3 | Core policy/procedure editor; depends on M2 contract | Normal punctuation, multiline paste, multi-paragraph numbered steps, substeps, tables, images and callouts survive save/reopen; unsupported syntax and external edits are preserved | P2, US-03/04 |
| M4 | Document-centred UI and application services; depends on M2/M3 | Nontechnical synthetic journey without JSON, hashes or transaction IDs; clear draft/approved/published states; actionable failures and recovery | P1-05, P3, P4 |
| M5 | Complete controlled outputs, maintenance and portability; depends on M4 | Printed ID/revision/dates; logo/font/page furniture; approved-only rebrand; working published references; complete register/review dashboard; tested portable export and new-draft reimport | P4-05/06, P5, US-09/12/17 |
| M6 | Release acceptance; depends on M1–M5 | Full user-story matrix; real Windows interruption/disk-full/read-only tests; clean backup restore; accessibility/performance evidence; offline installer, signing and licence review; no unresolved critical defects | P6 |

## Representative acceptance document

Use synthetic policy metadata, a responsibility table, multi-paragraph numbered procedure with substeps, a warning, a diagram, an external reference, a linked procedure and a reusable clause.

Exercise create → edit → save → close/reopen → preview → review → approve → publish → revise draft → rebrand approved output → interrupt/recover → export/restore. Record commit, platform, renderer, commands and observed results. Test image/include approval first because the current preflight blocks them.

## Deferred work and scope

Keep existing automation and DOCX import within documented limits while the core journey is repaired. Broader automation, rich table layouts, comments/tracked changes, CrabMark and extra platforms require explicit scope/decision work. No calendar estimate or release date is implied.

This plan prioritises work within the existing product scope. It does not approve a canonical JSON migration, multi-user workflow or removal of existing acceptance requirements.

