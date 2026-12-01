# Workspace configuration (experimental)

Keep the private workspace and staff output in separate, non-overlapping directories. Staff should have read-only access to output, not to source, history, configuration or backups. PolicyLoop requires a single cooperating writer; do not edit configuration or output concurrently with publication.

## Admin setup

1. Create empty private and staff roots on durable storage; never overlap them or share staff write access with authors' cloud sync tools that rewrite published bytes.
2. Install WebView2 (or use the offline bootstrapper packaged with a release build). Supply a verified Typst CLI for PDF; optional Pandoc only for DOCX review import ([ADR-012](DECISIONS.md) still open for redistribution).
3. Open the desktop app or CLI against those roots. Configure themes, templates and output profiles below before first publication.
4. Schedule review reminders with the host OS only ([SCHEDULING.md](SCHEDULING.md)); PolicyLoop is not an always-on service.
5. Practise [BACKUP_RESTORE.md](BACKUP_RESTORE.md) on a synthetic workspace before production data exists.
6. End-user steps: [USER_GUIDE.md](USER_GUIDE.md).

## Themes

Theme YAML files live in the private themes directory. Schema version 1 supports brand, accent, body_size, heading_size, alert_accents, container_accents and boxes. Child themes use extends; box properties inherit independently.

```yaml
schema_version: 1
tokens:
  brand: Example
  accent: '#245b59'
  body_size: 11
  heading_size: 18
  boxes:
    warning:
      background: '#fff5df'
      border_pt: 2
      padding_pt: 12
```

Colours use six hexadecimal digits. Border thickness is 1–4 pt and padding 2–24 pt. Check contrast and compiled output before distribution.

## Templates

Built-in defaults are collection-specific. Custom templates are private JSON records with schema_version, name and body. Body is literal Markdown without frontmatter; document identity and collection metadata are supplied separately. Custom templates are explicitly selected, not automatic defaults.

## Output profiles

Profiles select HTML and/or PDF. Names and generated filenames are stable. Editing is restricted to profiles without prepared publication history; use a separately planned migration for existing output.

## CLI

All commands below take PRIVATE STAFF first, followed by the listed arguments.

| Command | Additional arguments |
| --- | --- |
| theme-list | none |
| current-impact | none |
| published-reviews | YYYY-MM-DD |
| published-reminders | YYYY-MM-DD |
| metadata-diagnostics | relative-document.md |
| custom-template-create | template-id JSON-file |
| custom-draft | relative-document.md template-id document-id title collection |
| build-draft-pdf | relative-document.md theme absolute-typst-executable |

Published reminders use committed replacement lineage and captured approved metadata, not working draft dates. Unresolved lineage or approval errors stop reporting rather than silently choosing another revision. CLI draft creation currently requires collections whose mandatory metadata can be satisfied by the supplied fields.

These interfaces are implementation-stage and have not passed runtime acceptance. Never use live clinical documents as test fixtures.
