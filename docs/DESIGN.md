# Interaction design

**Status: intended experience.** This is a workflow specification, not a description of the current engineering shell. Current capabilities are in STATUS.md; visual styling guidance is in [the visual reference](design/VISUAL_REFERENCE.md).

Design for one administrator creating and maintaining policies/procedures. Staff read published files outside this application. Approval names are local recorded names, not authenticated accounts.

## Navigation and context

Use Library, Reviews, Brand & templates, and Workspace/Tools. A document opens a focused workspace with editing, details, review/history and preview. Publication can be entered from the document or an approved-selection queue.

Always distinguish working edits, approved version and currently distributed version. Example: “Published v3 · New draft in progress”. Approval and distribution are separate facts; a single linear status badge is insufficient.

## Journeys

| Surface | User decisions | Required states and outcomes |
| --- | --- | --- |
| Welcome/workspace | Open recent workspace or choose private/staff folders | Native folder selection; overlap errors; clear permissions guidance; offline/local operation |
| Library | Find, filter, create and open documents | Title/ID/type/owner/review date; published version and draft indicator; duplicate-ID warning |
| Document | Write, insert content, inspect details and preview | Visual default for the supported policy profile; source alternative; outline and find; tables/images/callouts at cursor; save/saving/unsaved/conflict states |
| Details | Set owner, dates and required collection metadata | Labelled fields and date controls; immutable ID explanation; preserve advanced unknown fields |
| Review | Inspect exact changes and approve or return | Compare against approved version; include metadata/shared-clause changes; show missing sections, placeholders, assets and references; explain blockers |
| Publish | Choose approved versions, inspect output/impact and confirm | Actual rendered preview; destination; replacements/removals; progress; verified local result or actionable recovery |
| Reviews | Prioritise maintenance | Published dates by default; draft dates labelled separately; overdue/due-soon filters; open document; complete register |
| Brand | Change shared presentation and inspect impact | Logo/fonts/page furniture; actual rendered sample; affected approved documents; content revision unchanged on presentation rebuild |
| Tools/recovery | Import, back up, restore or resume | Preview consequences; preserve original data; automatically surface interrupted work with safe next actions |

These are planned interaction requirements. Controls should be exposed only when their complete supported journey works.

## Publication interaction

The primary flow is Select approved documents → Preview and check → Publish. Generate transaction IDs internally. Preparation, staging, sealing, archiving and readiness are internal operations with progress, not separate decisions the administrator must execute.

Show exactly which frozen version will be distributed. Preview the same build bytes that will be published. Confirm destination and any changed/removed staff files. On failure, explain which steps completed, what staff can currently access and whether resume or restoration is safe. Put hashes, journals and renderer paths in technical details.

## Editing and recovery

Support ordinary punctuation and multiline paste with explicit conversion diagnostics. Unsupported content should remain as protected blocks when feasible; otherwise explain the affected operation and preserve the source.

Guard navigation with unsaved edits. Autosave does not replace an explicit saved/conflict indicator. External changes require reload, preserved copy or reconciliation against inspected bytes. Render/conversion progress needs safe cancellation; do not imply cancellation rolls back already committed output.

Distinguish approval revocation from withdrawal of a published document. A withdrawal journey must explain and verify staff-file changes while retaining history.

## Accessibility and language

Provide keyboard navigation, visible focus, a skip link, labelled controls, announced status/errors and reduced motion. Meet WCAG AA contrast; never communicate status by colour alone. Prefer one primary action per context, with destructive actions clearly labelled and confirmed.

Use Australian English and plain labels such as “Approve this version”. Avoid raw JSON, digest entry and internal command names in normal flows. Say “Runs locally; folder sync is managed separately”. Do not claim files remain only on this PC when a user chooses synced folders.

No account control, multi-user avatars or staff portal is required under the current product scope.

