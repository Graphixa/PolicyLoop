# Desktop workflow (pre-1.0)

Use synthetic documents only until runtime acceptance is complete. Open separate private and staff roots. Only one cooperating writer may use the workspace; prevent external edits during publication. Local actor names are recorded assertions, not authentication.

**Current interface.** The main screens (**Home**, **Library**, **Published**, **Review dates**, document tabs, the **Publish** wizard and **Settings**) orchestrate document workflow, recovery, branding, templates, backup, DOCX import and local automation. See [USER_GUIDE.md](USER_GUIDE.md) and [UX_BRIEF.md](UX_BRIEF.md). These flows are verified with automated tests and the in-app browser against synthetic data, not yet in a running Tauri window.

## Fallback tools under Settings > Maintenance

**Show advanced tools** under **Settings > Maintenance** remains temporarily for workflows not yet migrated into the main interface:

- **Governance escape hatches:** withdraw or supersede approval candidates and inspect digests or historical snapshots.
- **Output profiles & theme-only batch rebuilds:** configure HTML/PDF output profiles, prepare profile migrations, inspect dependency impact, rebuild approved sets under a new theme, and inspect or restore missing committed artefacts.
- **Document moves, assets & metadata diagnostics:** move or rename documents with link migration, inspect move journals, import raster assets, validate metadata diagnostics and export the legacy CSV register.
- **Private draft PDF preview:** compile a draft PDF preview using an explicit trusted local Typst executable.

Long operations are synchronous. No automatic publication, authenticated approval, guaranteed cloud permissions or tamper-proof audit history. Never use live clinical data for testing.
