# Document format contract

Markdown remains authoritative for document content under accepted ADR-002. This documentation change introduces no format migration. The current workspace schema is 1; unsupported versions must be rejected.

## Files and authority

UTF-8 .md files use YAML frontmatter and a CommonMark/GFM-derived subset with controlled extensions. YAML contains immutable document ID, title, collection and other metadata such as owner and review_date. Approval status belongs to durable revision records, not editable frontmatter.

Editor JSON is disposable. Persisted approval candidates, histories, publication manifests and archives are durable even when encoded as JSON. Do not delete them as caches. Keep assets as ordinary files; approval pins their bytes.

Example:

```markdown
---
id: CLN-POL-001
title: Infection Prevention and Control
collection: policies
owner: Clinical Governance
review_date: 2027-12-01
---

## Purpose

Establish consistent practices.
```

The layout generates the title. Dates use ISO 8601. Unknown metadata must survive unrelated edits; the current structured metadata form edits scalar strings and leaves other structures to source mode.

## Capability matrix

Code-inspected baseline: main 7786d99. “Native” means crates/format/src/rich.rs and its renderers, not the separate strict spike adapter. “Available” means implemented, not desktop-accepted. PDF generation also requires the trusted renderer. See STATUS for evidence.

| Construct | Native parse | Visual editing | Draft preview | New approval / approved output |
| --- | --- | --- | --- | --- |
| Paragraphs, ATX headings | Available | Narrow gate and exact-source check | Available | Available |
| Strong/emphasis/strike, inline code | Available | Restricted canonical forms | Available | Available |
| HTTP(S)/mailto links | Available | Restricted | Available; PDF rejects link titles | Approval rejects PDF-incompatible link metadata |
| Nested single-paragraph lists | Available, bounded depth | Canonical tight lists only | Available | Available |
| Multi-paragraph list items | Rejected | Not reliable across native path | Rejected | Rejected |
| Flat GFM pipe tables | Available | Source builder only | Available | Available |
| Local raster images | Available with supplied verified assets | Source controls only | Blocked: draft path supplies no assets | New capture blocked by asset-free preflight; captured-image render path exists |
| GitHub alerts | Available | Source insertion only | Available | Available for supported paragraph content |
| Footnotes | Restricted implementation | Source only | Available for accepted subset | Available for accepted subset |
| example/definition directives | Restricted implementation | Source only | Available for accepted subset | Available for accepted subset |
| include components | Dependency expansion exists outside parser | Source picker/insertion | Blocked: no draft expansion | New capture blocked before expansion; pinned render path exists |
| Fenced code, task lists, generic blockquotes | Rejected by current rich adapter | Not an integrated capability | Rejected | Rejected |
| Reference-style link/image definitions | Rejected, including unused definitions | Source retained | Rejected | Rejected |
| Relative document links / fragment links | Parser accepts some forms | Not a complete workflow | HTML/PDF restrictions differ | No complete cross-document publication contract |
| Raw HTML, MDX, arbitrary Typst, Mermaid, merged tables | Not a supported profile | No controls | Reject or escape as appropriate | Must not silently degrade |

The native parser restricts combinations too: alerts do not support arbitrary nested blocks; directive-containing documents reject lists/tables; list items do not hold multiple paragraphs. Isolated support is not a promise that every combination works.

## Preservation and diagnostics

Never silently flatten unsupported syntax, unknown metadata or assets. Keep source mode available for retaining/editing source; source editing does not imply preview or approval support. Preserve unsupported spans verbatim or block the affected visual operation with an actionable diagnostic.

No-op visual edits should preserve original bytes. For changed content, documented harmless whitespace normalisation is permissible only with semantic preservation. Main currently rejects visual entry when the editor would normalise source; that stricter implementation is a usability gap, not a permanent byte-equality requirement.

Main's visual regex also rejects ordinary punctuation and multiline paste. Replace those guards with parser-backed capabilities and shared conformance fixtures; do not remove loss prevention to bypass the issue.

## Controlled extensions and portability

Experimental image suffix:

```text
![Alt](../assets/image.png){width=50% align=centre caption=Stage%201}
```

Width is 1–100 percent; alignment left/centre/right; caption percent-encoded UTF-8. This is PolicyLoop syntax, not universal Markdown interoperability.

A standalone include uses {{include:components/name.md}}. Dependency discovery/expansion validates bounds, paths and cycles; new approval is currently blocked as above. Do not advertise it as an accepted complete authoring journey.

Portable export should explicitly expand shared clauses, copy assets and provide standard fallbacks for custom constructs with a conversion report. This is planned. Markdown clipboard/import/export in another app does not guarantee preservation of presentation or governance.

Keep a single authoritative body. Do not introduce independently editable Markdown and JSON copies. Rich canonical JSON is a future decision only if requirements such as merged cells, tracked changes or anchored comments justify it. CrabMark remains deferred; no automatic or lossless migration is promised.

## Conformance requirements

Shared fixtures must cover parse → editor → serialise → native parse → HTML/PDF, including combinations, punctuation, multiline paste, nested lists, tables, images, includes, Unicode, CRLF, unknown metadata and external changes. Report preservation, rejection and conversion separately. A feature becomes accepted only after its full user journey is evidenced.

