# User guide (pre-1.0)

Australian English. Use synthetic documents until release acceptance is complete.

## Start here

1. Install using the pinned setup in [SETUP.md](SETUP.md) (developers) or a verified Windows MSI ([RELEASE_READINESS.md](RELEASE_READINESS.md)). The MSI may bundle Typst under `renderer\`; publication can select **Use bundled Typst**. Online install has been smoke-tested; treat unsigned builds as experimental.
2. Keep **private source** and **staff output** in separate folders. Staff need read-only access to output only.
3. Open or create a workspace in the desktop app. The **Home** screen lists what needs attention and recent documents; **Library**, **Published** and **Review dates** are in the left navigation. Documents open in tabs.

## Everyday authoring

- **New policy** creates a draft in a collection (the first collection is created if there are none). Required details are checked before saving.
- The editor offers headings, bold, italic, strikethrough, code, links and lists. Documents that use anything it cannot hold without loss (for example tables) open in **Source** view and are never altered by opening them.
- Changes save automatically about a second after you stop typing, and **Ctrl+S** saves immediately. If saving fails, autosave pauses, your text stays on screen and you can try again.
- If another program changes the file, the document updates by itself when you have no unsaved changes. Otherwise you choose **Keep my changes**, **Use the version on disk** or **Compare**.
- **Set review date** changes the document, so a published document becomes a new draft until it is approved and published again.
- Insert tables, imported assets and `{{include:…}}` component references from the Source view tools. Scan working references before replacing a unique include.

## Approval and publishing

- A document is **Draft**, **Awaiting approval**, **Approved** or **Published**. The state is worked out from the document's history, never typed in; any edit after approval makes it a Draft again.
- The main button changes with the state: **Send for approval**, **Approve**, **Publish**, or **Create new draft** for a published document. **Return to draft** is available while awaiting approval or approved.
- Only drafts can be edited. A published document stays live while you edit its new draft.
- The version number changes only when you publish. It counts the distinct revisions published for that document ("v3 is live · next is v4"). Nothing about a draft is visible to staff.
- **Publish** checks the document, shows a preview of exactly what staff will see, then publishes. The result stays on screen with **Show in folder**. An approved document is never changed by publishing, and an earlier published file is kept if publishing fails.
- Approvals are recorded under the name set in **Settings > You**.
- **Settings** provides dedicated pages for **General**, **Branding**, **Templates & collections**, **Backup**, **Import** (DOCX via local Pandoc), **Automation**, and **Maintenance** (interrupted-publication and interrupted-save recovery). **Show advanced tools** under **Settings > Maintenance** retains legacy fallback controls for candidate withdrawal/supersession, output profiles, theme-only batch rebuilds, move/rename recovery, CSV register export and asset import. See [DESKTOP_WORKFLOW.md](DESKTOP_WORKFLOW.md).

## Further reading

- [CONFIGURATION.md](CONFIGURATION.md) — themes, templates, profiles, CLI
- [BACKUP_RESTORE.md](BACKUP_RESTORE.md) — export, verify, restore
- [DOCUMENT_FORMAT.md](DOCUMENT_FORMAT.md) — syntax and loss matrix
- [SCHEDULING.md](SCHEDULING.md) — OS scheduling for reminders (no always-on agent)
- [RELEASE_NOTES.md](RELEASE_NOTES.md) — current release narrative
