# Desktop workflow (pre-alpha)

Use synthetic documents only until runtime acceptance is complete. Open separate private and staff roots. Only one cooperating writer may use the workspace; prevent external edits during publication. Local actor names are recorded assertions, not authentication.

## Author and review

Create a collection and a managed document. Edit source or use the visual editor only for supported syntax. Visual list controls offer bullet and numbered lists and indent/outdent. Only canonical tight-list source that passes exact-source and editor-model checks is admitted; unsupported or non-canonical lists remain in source mode. Runtime conformance is pending. The metadata form supports scalar string mappings; applying changes normalises YAML formatting but preserves body bytes. Save explicitly, validate metadata, create a checkpoint and request review. Capture a candidate for that checkpoint, inspect the revision and candidate digest, and explicitly finalise approval. Approval does not write staff files.

## Configure and preview

Create a theme and output profile in private configuration. Generate HTML/Typst source previews or a private PDF preview from saved source. PDF generation requires a trusted local Typst executable; packaging and offline acceptance remain outstanding.

## Publish

Enter a unique transaction ID, profile, theme and explicit approved document/revision selections. Prepare the private plan. Stage each artifact, inspect staging, seal, archive and verify readiness. For a new publication, inspect staff artifacts and explicitly commit. Existing staff files must not be overwritten by first-time publication.

For a replacement, enter the previous committed transaction, check and reserve replacement, inspect progress and execute with exclusive external access. Presentation rebuilds require unchanged substantive dependencies. If interrupted, inspect before resuming. Do not delete journals or archives to bypass errors. Missing artifact restoration is restricted to verified, still-approved output. PDF verification requires deterministic rebuilds; a mismatch blocks distribution.

## Import and backup

DOCX conversion uses optional trusted local Pandoc. Review converted Markdown, warnings and media names before accepting a digest-bound private draft. Media contents and formatting require manual inspection after import. Export private backups to new directories and verify them. Close the workspace before restoring into a new private root; staff output is not restored.

## Limitations

Controls are implementation-stage, not runtime-verified. Long operations are synchronous. No automatic publication, authenticated approval, guaranteed cloud permissions or tamper-proof audit history. Do not use live clinical data for testing.

The source insertion panel can append a reusable component reference using a workspace-relative `components/...md` path. Insertion validates syntax only; it does not establish target existence or approval. Existing dependency discovery and approval capture remain authoritative. Reference replacement is currently available in source mode.
