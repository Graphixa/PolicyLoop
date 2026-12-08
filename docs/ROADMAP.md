# Delivery roadmap

Updated 8 December 2026 from main `75e532f`. Current implementation and new verification are recorded in [STATUS.md](STATUS.md). **No milestone is accepted for release.** Existing code is retained unless a demonstrated defect requires changing it.

| ID | Deliverable and dependency | Acceptance evidence | Legacy trace |
| --- | --- | --- | --- |
| M1 | One accurate development and documentation baseline | Current documentation map; code-traced format matrix; current CI scope; preserve ADR-017/018 and dated evidence; no obsolete PR #1 reconciliation or Phase 0 rebuild instructions | P0, P1-01, UX-08 |
| M2 | Validated dependency pipeline for preview, approval and publication; follows M1 | Direct image, include and included-image journeys; missing/malformed assets fail; captured dependencies remain immutable; changed dependencies block approval/rebrand; frozen previews never read working dependencies | P2-03/05, P3, P4 |
| M3 | Everyday policy authoring; follows M2 contract | Punctuation, multiline plain-text paste, numbered multi-paragraph steps/substeps survive save/reopen and native rendering; complete visual table/image journey; external edits and unsupported content remain protected | P2, US-03/04 |
| M4 | Native desktop acceptance of existing document-centred workflow; follows M2/M3 | Execute the representative policy in the Windows app, including real IPC, folder/file pickers, renderer discovery, autosave, approvals, PDF publish, recovery and keyboard/screen-reader checks | UX-01–08, US-19–23 |
| M5 | Controlled output and portability; follows M2 and uses existing UI | Rebrand approved content without changing its revision; restore missing staff files; backup/verify/restore approved history and assets; complete publication/review register, references, page furniture and remaining branding requirements | P4-05/06, P5, US-09/12/17 |
| M6 | Release acceptance; follows M1–M5 | Complete user-story matrix; offline clean Windows installation; real termination/disk-full/read-only scenarios; 250-document PDF batch measurement; licence review, signing and installer/checksum evidence; no unresolved critical defects | P6 |

## Current execution order

1. Reconcile documentation and preserve the existing Home/Library/Published/Review dates/Settings interface.
2. Repair image/include preflight and working previews. Prove the shared source and asset path with real Typst.
3. Improve punctuation, paste and multi-paragraph procedure steps with shared semantic checks; complete visual table/image authoring separately if its conformance remains incomplete.
4. Execute [native Windows acceptance](acceptance/WINDOWS_JOURNEY.md), fixing each reproducible defect in a small change.
5. Complete controlled-output gaps, then the release gates. Never infer desktop acceptance from a fake backend or a compile-only CI job.

[The historical roadmap](archive/2026-12-08/ROADMAP.md) preserves all original P/UX identifiers and dated evidence. [User stories](../user_stories.md) retain their US identifiers. [Acceptance coverage](acceptance/COVERAGE.md) tracks remaining work; automated tests do not close the native Windows gates.

## Scope

Keep Markdown authoritative, the approved-only publication model, separate private/staff roots and the single-author Windows desktop product. Keep the current application rather than rebuilding its screens. No canonical JSON migration, mandatory cloud service, new multi-user workflow or release date is authorised by this plan.
