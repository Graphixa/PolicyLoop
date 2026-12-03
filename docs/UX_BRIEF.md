# PolicyLoop desktop UX brief

Status: accepted 2026-12-02 (maintainer). Supersedes the stacked-panel layout described in the earlier `DESIGN.md` app-shell IA. The visual tokens in `DESIGN.md` still apply (ADR-014); this document governs structure, vocabulary and flow. The build sequence is in `docs/design-build-plan.md`; the decision is ADR-015.

## 1. Product in one paragraph

PolicyLoop is a Windows desktop application for one administrator who writes, approves and publishes clinic policies. Policies are Markdown files in a private folder. Only approved snapshots are published, as read-only PDF/HTML, to a separate staff folder. The app should feel like Word's start screen plus a VS Code-style tabbed editor: a Home dashboard, a library, a calm writing surface, and one clear next step for every document.

## 2. Who uses it

One administrator (often a practice manager) who is competent with Word but not with Markdown, Git or servers. She writes a few policies a month, must keep them current, and must be certain that staff never see drafts. Anxiety to design for: "Did I just publish something I did not mean to?" and "Did I lose my work?"

## 3. Vocabulary (fixed)

| Concept | Word in UI | Never use |
|---|---|---|
| Working file, editable | Draft | "Working copy", "source" (outside Source view) |
| Sent to the approver | Awaiting approval | "In review" (collides with review dates) |
| Frozen approved snapshot | Approved | |
| Staff can see it | Published | "Live" as a state (use "live" only as "v3 is live") |
| Scheduled re-check of a policy | Review date ("Set review date") | "Reviews" as a nav item |
| Moving a draft to the approver | Send for approval | "Send for review" |
| Public number | Version (v1, v2 …) | "Revision" in UI (internal) |
| Autosaved internal snapshot | Restore point | "Checkpoint" in UI (internal) |

Version rule (maintainer decision, 2026-12-02): **the version number increases only when a document is published.** Saving never changes it. Drafts show the version they are based on; an approved document shows "Will publish as v4".

Australian English throughout: "organise", "colour", "licence" (noun), dates as `2 Dec 2026`, `d MMM yyyy`.

## 4. Information architecture

- **Left navigation:** Home, Library, Published, Review dates, then Collections (with counts), then Settings at the foot. A collapse control. A permanent note: "Your drafts stay here. Only published policies go to staff."
- **Tab strip (top of work area):** Home is a pinned tab. Each open document is a tab with a state icon, title, unsaved dot and close button. `+` opens New policy. Ctrl+W closes, Ctrl+Tab cycles, Ctrl+S saves immediately, Ctrl+P opens quick find. Closing a tab never discards edits without a prompt.
- **Status bar:** save state ("Saved on this PC", "Saving…", "Not saved — retry"), word count, workspace private path, staff path.
- **Document view:** header (breadcrumb, title, state chip, version line, one primary button, overflow menu), formatting toolbar, page surface, and a collapsible right inspector.
- **Inspector tabs:** Properties, Outline, History, Approval, Used in.

## 5. Screens

### Welcome (no workspace open)
Open recent workspace, Open a folder, Create a workspace. Two folder pickers are always labelled "Private source" and "Staff output" with the rule "Only approved policies are written to the staff folder." Recent workspaces are remembered on this PC.

### Home
Greeting, three actions (New policy, Open a document, Published library), recent documents (title, ID, collection, state chip, version line, last edited), Needs attention (documents awaiting approval, reviews overdue or due within 30 days, interrupted publishing, files changed outside the app), workspace footer (last backup, theme, staff folder).

### Library
Search by title, ID or collection; filter by collection and state; sortable columns. Rows open a document tab. New policy button. Empty states are specific ("No policies in Clinical care yet").

### Published
What staff see now: title, ID, collection, live version, published date, review date, file type. Actions per row: Open published file, Show in folder, Create new draft. A "Check staff folder" action verifies that the staff folder still matches the record and lists differences.

### Review dates
Overdue, Due in 30 days, Later, No review date. Columns: title, review date, days overdue/remaining, state, owner. Row action "Set review date". Export register (CSV).

### Document (editor)
A real rich-text surface (see §7). Source view shows the actual Markdown file including front matter. Read-only presentation with a banner when Awaiting approval, Approved or Published; the primary button explains the next move.

### Publish wizard (modal, three steps)
1. **Check** — what will be published (document, version it will become, formats), validation results, dependencies changed.
2. **Preview** — the rendered page(s) using the workspace theme.
3. **Confirm** — "Publish v4 to C:\\Staff\\Policies", what v3 becomes (kept in archive, replaced for staff), then Publish. The result screen is persistent: version, files written, folder, Open file, Show in folder, Undo is not offered (publication is immutable; withdraw is separate).

### Settings
Branding and theme (impact preview then rebuild), Templates and collections, Workspace (folders, administrator name, close workspace), Backup and restore, Import from Word, Automation, Maintenance (recovery, moves, advanced tools).

## 6. One next step per document

| Derived state | Primary button | Secondary | Editable |
|---|---|---|---|
| Draft (never published) | Send for approval | Save restore point | Yes |
| Draft based on v3 | Send for approval | Compare with v3 | Yes |
| Awaiting approval | Approve | Return to draft | No |
| Approved | Publish | Return to draft (discards approval of this snapshot from the workflow, history kept) | No (confirm to edit) |
| Published | Create new draft | Show in folder | No until a new draft starts |

"Send for approval" records a restore point automatically. "Approve" freezes that exact snapshot. "Publish" is the only step that changes what staff see and the only step that increases the version.

## 7. Editor requirements

Toolbar: paragraph style (Paragraph, Heading 1–4), bold, italic, underline where supported, strike, bullet, numbered, task list where supported, quote, link, table, image, callout (Note, Tip, Warning), footnote, reusable clause, horizontal rule, undo, redo, Source toggle. Slash menu inserts blocks at the cursor. Unsupported syntax is never silently dropped: it is shown as a protected block and the user is told the document needs Source view. Autosave writes the working file only; restore points are created at "Send for approval" and manually.

## 8. States the design must cover

Empty library; no workspace; read-only states; saving, saved and save-failed; file changed outside the app (Keep my changes, Use the version on disk, Compare — no option is preselected and nothing is overwritten without a choice; see the 2026-12-02 implementation note in §9); interrupted publishing (blocking prompt at launch: Resume or Roll back); staff folder unavailable; validation errors on approval; very long titles; 250 documents; keyboard-only operation; high zoom (150%, 200%).

## 9. Prototype review (Figma Make, reviewed 2026-12-02)

### Adopt as is
Left navigation and collections; Home composition; pinned Home tab and closable document tabs with state icons; one contextual primary button; publish wizard shape with the version revealed only at Confirm; read-only banners; private/staff note in the sidebar; Settings grouping; the compare dialog structure; the interrupted-publishing dialog.

### Change
1. "Reviews" meant two things. Rename the nav item to **Review dates**; rename the workflow verb to **Send for approval** and the state to **Awaiting approval**.
2. The review screen used Library columns. Use review date and days overdue/remaining; give "Due soon" its own empty state ("Nothing is due in the next 30 days").
3. State and version labels contradicted each other ("Approved · v1 · live"). Use the lines in §3 and §6.
4. Publishing ended in a toast. Replace with a persistent result view (§5).
5. The conflict dialog defaulted to "Merge both". Implemented as a banner scoped to the affected document with three explicit choices and no default: **Keep my changes** (the replaced version is written to the recovery files by the core save), **Use the version on disk** (asks before discarding unsaved text) and **Compare**. A separate "Keep both" copy was not built because the core has no API for writing a sibling document; record as a follow-up if wanted.
6. Insert opened a modal that appended to the document end. Use a slash menu/popover at the cursor. Add a link control.
7. Source view must show the real file (front matter and Markdown), and the formatting toolbar must be disabled there.
8. Recovery of interrupted publishing must appear on launch, not only under Settings.
9. Inconsistent dates (`14/08/2026` and `22 Apr 2026`): use `2 Dec 2026`.
10. Remove marketing copy from utility screens; remove the Published "Published" chip on every row.
11. Settings: style the file input; the Automation section must describe the real feature (declarative triggers, dry run).
12. Accessibility: tab and tablist roles on document tabs; `aria-current` on navigation; `lang="en-AU"`; 13–14 px minimum text; a verified focus ring on every control.
13. Validation: the New policy dialog needs collection, owner and review date.

### Not reusable
The prototype editor is a plain-text `contenteditable` using the deprecated `execCommand`. The editor is rebuilt on Tiptap with Markdown round-trip tests (ADR-015).

## 10. Backend support required

Document summaries (derived state, version, last edited, review date); a derived published-version count; one-call workflow operations (send for approval, approve, publish) with the existing safety checks; reveal/open published files; recent workspaces; workspace status for window reload. See `docs/design-build-plan.md` phases 1 and 6.
