# Product requirements

**Status: intended scope and outcomes.** This is not an implementation checklist. See [STATUS.md](STATUS.md) for current capabilities and [ROADMAP.md](ROADMAP.md) for delivery priorities.

## Purpose

PolicyLoop is Astro-inspired file-first publishing with rich semantic authoring and controlled document governance. Target users are small organisations, initially allied health clinics, with one administrator and many read-only consumers. It is not a clinical records system.

## Personas

Administrator: imports, authors, approves, publishes and maintains policies. Staff reader: accesses current approved outputs without installing PolicyLoop. Developer: extends templates, formats and automation using documented files and CLI.

## 1.0 scope

Workspace creation/opening; collection schemas and defaults; searchable library; Markdown visual/source editing; assets; metadata; revision history and comparison; explicit approval; PDF and static HTML preview/publication; central theme editor and templates; dependency-aware batch rebuild; shared content and document references; review dashboard and CSV register; basic declarative automation and headless CLI; backup/restore; optional DOCX migration with review; Windows installer and offline operation.

## Lifecycle

A revision progresses from draft through review and approval to publication. A document may simultaneously have a current published revision and a newer working draft. Review is a local workflow, not independent sign-off. An existing published revision remains current while a new draft exists. Approval freezes content, metadata and substantive dependency hashes. Publish only approved snapshots. Presentation-only rebuilds retain content version, increment build ID and archive exact previous bytes. Changes to shared substantive clauses require reapproval of affected documents. The intended published-document withdrawal journey removes current output after confirmation and preserves history. Candidate withdrawal in the current UI only revokes eligibility and does not remove staff files; completing the distribution workflow remains required. Rollback is an explicit new publication event, never history deletion.

## Core journeys

Create workspace → choose private source and separate staff output → configure collection/theme → create or import document → edit and preview → validate → approve → publish → verify local output → monitor review dates. Cloud sync is external and asynchronous; local publication is not proof of remote delivery.

## Non-goals for 1.0

Multi-user editing, server hosting, authentication/SSO, staff acknowledgements, electronic signatures, legal compliance certification, patient records, arbitrary Word layout fidelity, mandatory CrabMark, mobile apps, cloud API integration, executable user scripts by default. macOS/Linux are future targets unless separately validated.

## Success

A nontechnical administrator can create, revise and publish a policy without editing code; change a logo once and rebuild affected approved documents; restore history and recover from interrupted writes; staff see only the designated current outputs. All source remains readable without PolicyLoop.

