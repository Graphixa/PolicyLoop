# User guide (pre-1.0)

Australian English. Use synthetic documents until release acceptance is complete.

## Start here

1. Install using the pinned setup in [SETUP.md](SETUP.md) (developers) or a verified Windows MSI ([RELEASE_READINESS.md](RELEASE_READINESS.md)). The MSI may bundle Typst under `renderer\`; PolicyLoop finds it automatically (see [PDF publishing](#pdf-publishing)). Online install has been smoke-tested; treat unsigned builds as experimental.
2. Keep **private source** and **staff output** in separate folders. Staff need read-only access to output only.
3. Open or create a workspace in the desktop app. The **Home** screen lists what needs attention and recent documents; **Library**, **Published** and **Review dates** are in the left navigation. Documents open in tabs.

## Everyday authoring

- **New policy** creates a draft in a collection (the first collection is created if there are none). Required details are checked before saving.
- **Library** lets you filter, sort, spot duplicate IDs (**Duplicate ID** badge), open a policy directly via **Find by ID**, or **Move** / rename a policy after previewing whether other documents link to it. **Move / Rename** is also in each document header, and interrupted moves can be resumed or reconciled under **Settings > Maintenance**.
- The editor offers headings, bold, italic, strikethrough, code, links and lists. Documents that use anything it cannot hold without loss (for example tables) open in **Source** view and are never altered by opening them.
- Changes save automatically about a second after you stop typing, and **Ctrl+S** saves immediately. If saving fails, autosave pauses, your text stays on screen and you can try again.
- If another program changes the file, the document updates by itself when you have no unsaved changes. Otherwise you choose **Keep my changes**, **Use the version on disk** or **Compare**.
- **Set review date** changes the document, so a published document becomes a new draft until it is approved and published again.
- **Properties** in the document inspector lets you edit scalar custom properties, add new scalar keys, run **Check properties** diagnostics, or export a read-only copy with **Download .md copy**. Opening arbitrary local Markdown files outside the workspace is retired (ADR-018) so workspace root boundaries, asset paths and history stay protected.
- Use **Preview as PDF** in the document header to proof any open document with Typst `0.13.1` before approval or publishing (see [PDF publishing](#pdf-publishing)).
- Insert tables, imported PNG/JPEG/GIF images (via **+ Insert > Image**, `/image` in Visual mode, or **Import image…** in Source tools) and `{{include:…}}` component references cleanly into your policy. Scan working references before replacing a unique include. Draft preview and approval resolve current image/include dependencies; approved output retains captured bytes. Missing or invalid dependencies block the affected operation. Tables and images still use Source editing rather than a complete visual-editing workflow.

## Approval and publishing

- A document is **Draft**, **Awaiting approval**, **Approved** or **Published**. The state is worked out from the document's history, never typed in; any edit after approval makes it a Draft again.
- The main button changes with the state: **Send for approval**, **Approve**, **Publish**, or **Create new draft** for a published document. **Return to draft** is available while awaiting approval or approved.
- Only drafts can be edited. A published document stays live while you edit its new draft.
- Under the **Approval** inspector tab, you can check a restore point's approval candidate status and SHA-256 details, capture a candidate explicitly, withdraw a candidate with a recorded reason, or supersede an earlier candidate with a newer revision without affecting already published staff output.
- The version number changes only when you publish. It counts the distinct revisions published for that document ("v3 is live · next is v4"). Nothing about a draft is visible to staff.
- **Publish** checks the document, shows a preview of exactly what staff will see, then publishes. The result stays on screen with **Show in folder**. An approved document is never changed by publishing, and an earlier published file is kept if publishing fails.
- From **Published**, you can run **Rebuild all** (publishing approved and currently live revisions while keeping working drafts private), **Apply branding to published documents** (after verifying unchanged pinned dependencies), view the **Published review schedule** and reminders, and run **Restore missing file** if a staff file is missing. From **Review dates**, **Export register (CSV)** builds and downloads a CSV register safely.
- Approvals are recorded under the name set in **Settings > You**.

## PDF publishing

- Each published document gets a web page, plus a PDF when Typst 0.13.1 is available on this computer. The Publish preview lists the **Formats** and the exact files.
- PolicyLoop looks for Typst in its own `renderer` folder, then the location you chose, then the `POLICYLOOP_TYPST` environment variable, then `C:\Program Files\PolicyLoop\renderer\typst.exe`. **Settings > General > Publishing** shows where Typst was found, its version and how it was found, or why it was not found.
- **Choose Typst location…** (or typing the full path and **Use this location**) saves a location for this computer only, not in the workspace. Only the real `typst.exe` reporting version 0.13.1 is accepted: shortcuts, other programs, other versions and files inside the private or staff folders are refused with the reason. **Clear chosen location** removes it.
- If PDF will not be produced, the Publish preview says why and offers the fix:
  - *Typst not found*: the web page is still published. **Choose Typst location…** fixes it on the spot.
  - *Workspace first published as web pages only*: **Enable PDF publishing** adds a PDF for every document already published, from the same approved versions, then includes PDFs from then on. The current web pages stay published. The change reaches the staff folder in one recoverable step; if it is interrupted, PolicyLoop offers to resume or roll it back the next time the workspace opens. The same button is in **Settings > General > Publishing**.
  - If a workspace already publishes PDFs and Typst has gone missing, **Publish** is unavailable until Typst is found again, so a document never goes out without its PDF.
- A new workspace publishes both formats from the first publish when Typst is found.
- **Draft PDF preview:** click **Preview as PDF** in an open document's header to compile a private proof PDF (saving unsaved draft changes first if the document is editable). Preview PDFs are written atomically to PolicyLoop's temporary/app-cache preview folder (`policyloop-draft-previews`) — never to the staff output folder or private workspace — and revealed in Windows Explorer. If Typst `0.13.1` is unavailable, PolicyLoop displays the exact `typst_status` reason and does not write a preview file. Raw `.typ` source preview is retired from the desktop interface (ADR-018).
- **Settings** provides dedicated pages for **General**, **Branding**, **Templates & collections**, **Backup**, **Import** (DOCX via local Pandoc), **Automation**, and **Maintenance** (interrupted-publication, interrupted-save and interrupted-move/migration recovery). Desktop v1 uses a single `staff` output profile upgraded or migrated via **Enable PDF publishing** (ADR-017/ADR-018); multi-profile CRUD/fork UI controls, low-level stage/replacement forensic inspection, arbitrary raw-buffer creation and historical-revision selection are retired from the desktop interface while core library and CLI support remain in [CONFIGURATION.md](CONFIGURATION.md). See [DESKTOP_WORKFLOW.md](DESKTOP_WORKFLOW.md).

## Further reading

- [CONFIGURATION.md](CONFIGURATION.md) — themes, templates, profiles, CLI
- [BACKUP_RESTORE.md](BACKUP_RESTORE.md) — export, verify, restore
- [DOCUMENT_FORMAT.md](DOCUMENT_FORMAT.md) — syntax and loss matrix
- [SCHEDULING.md](SCHEDULING.md) — OS scheduling for reminders (no always-on agent)
- [RELEASE_NOTES.md](RELEASE_NOTES.md) — current release narrative
