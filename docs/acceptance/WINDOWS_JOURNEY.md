# Native Windows policy acceptance

Status: **pending**, not run in the Linux recovery environment. Use a disposable synthetic workspace and a build from the exact reviewed commit. Keep this record distinct from browser/fake-backend and core tests.

## Record the environment

Record commit SHA, Windows version/hardware, installation source, Node/npm/Rust versions if developing, Typst path/version/digest, screen resolution/scaling, operator, date and observed outcomes. Attach sanitised screenshots/PDFs where useful. Never use clinic or patient documents.

## Representative journey

1. Install/open the desktop app. Create a private source folder and separate staff folder using native pickers. Close/reopen offline; confirm the workspace and preferences persist. Overlapping roots must be refused.
2. Under Settings, set the administrator name and create a policies collection. Create/open a draft. Copy synthetic tests/fixtures/policy-journey/policy.md into content/journey.md, diagram.png into assets/diagram.png and clause.md into components/clause.md. Preserve unknown YAML metadata. These files are original synthetic fixtures.
3. Exercise ordinary punctuation and multiline plain-text paste in a separate visually editable draft. Save, close and reopen; verify paragraphs and characters. Exercise a multi-paragraph numbered procedure and nested substeps. The representative policy itself uses Source fallback for table/image content; record the outstanding visual-editing gap rather than treating this as US-03 acceptance.
4. Choose Typst 0.13.1 via the native picker; restart and confirm the chosen location persists. Clear it and test bundled/resource-dir discovery. Missing/wrong-version/unsafe locations must show an actionable reason. Record actual discovery source.
5. Preview the representative draft as PDF. It must include the table, numbered paragraphs, warning, diagram and expanded shared clause. The private preview must be outside both workspace roots; staff output must remain empty. Open the PDF in an ordinary viewer and inspect pagination/text/layout.
6. Send for approval, approve, preview publication and publish HTML/PDF. Verify staff files, version 1 and manifest/archive records. Edit a new draft and confirm staff files remain version 1. Delete a working image or change the clause: frozen approved preview must remain reproducible; new approval/rebrand with unresolved substantive changes must be blocked.
7. Restore working dependencies. Change branding and apply it to approved output. Verify source bytes/content version stay unchanged, presentation changes and prior bytes remain archived. Delete one staff file and restore it through Published without overwriting any external conflicting file.
8. Export/verify a backup outside both roots, restore into a new private folder and reopen it. Verify assets, unknown metadata, approval history and frozen output. Restore must not silently republish staff output.
9. Exercise external edits with clean and dirty documents; verify conflict choices, read-only approved states, tab-close protection, keyboard navigation, focus restoration, screen-reader announcements and 200% scaling.

## Controlled failure and release runs

Use disposable folders on a test Windows machine. Record before/after source and staff hashes. Exercise process termination during save/publication, read-only output and actual disk exhaustion, then reopen and recover. Never delete journals to bypass a conflict. Controlled unit-test hooks do not count as these tests.

Measure the 250-document library and PDF batch on recorded hardware. On a clean VM with networking disabled, install the MSI, open a workspace, publish PDF and uninstall while preserving user data. Record installer/signing/checksum and bundled font/licence review. Mark a gate accepted only after its complete evidence is reviewed.

For each step record **pass / fail / blocked / not run**, evidence and a reproducible defect. Do not turn “not run” into “pass”.
