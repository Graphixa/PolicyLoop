# Desktop workflow (pre-1.0)

Use synthetic documents only until runtime acceptance is complete. Open separate private and staff roots. Only one cooperating writer may use the workspace; prevent external edits during publication. Local actor names are recorded assertions, not authentication.

**Current interface.** The main screens (**Home**, **Library**, **Published**, **Review dates**, document tabs with **Preview as PDF**, the **Publish** wizard and **Settings**) orchestrate document workflow, recovery, branding, templates, backup, DOCX import and local automation. See [USER_GUIDE.md](USER_GUIDE.md) and [UX_BRIEF.md](UX_BRIEF.md). These flows are verified with automated tests and the in-app browser against synthetic data, not yet in a running Tauri window.

## Retired legacy panels and v1 desktop scope (ADR-018)

The legacy stacked-panel interface (`Show advanced tools` under **Settings > Maintenance**) is retired. All everyday authoring, approval, single-document and batch publishing, move/rename, recovery, backup, import and automation workflows run inside the main desktop application:

- **Single `staff` profile model:** v1 uses a single `staff` output profile (migrated to `staff-pdf` via **Enable PDF publishing** under **Settings > General > Publishing** or the **Publish** dialog when adding PDFs to an existing web-only workspace). Custom multi-profile CRUD/forking remains available in the `policyloop` CLI (`CONFIGURATION.md`), not the desktop UI.
- **Draft PDF proofing:** use **Preview as PDF** in the open document header to generate a temporary PDF in the app-cache/temp preview folder (`policyloop-draft-previews`, never the staff folder) and reveal it in Explorer; raw `.typ` source preview is retired.
- **Deprecated desktop actions:** low-level forensic publication inspection (`publication_stage_inspect` / replacement event logs), raw-buffer `create_document` / historical-revision approval selection, and standalone `.md` file open outside the workspace are retired from the desktop UI.

Long operations are synchronous. No automatic publication, authenticated approval, guaranteed cloud permissions or tamper-proof audit history. Never use live clinical data for testing.
