# Product requirements

<!-- impeccable:product-schema 1 -->

## Platform

Windows desktop (Tauri); browser development preview uses synthetic data.

## Purpose

PolicyLoop is Astro-inspired file-first publishing with rich semantic authoring and controlled document governance. Target users are small organisations, initially allied health clinics, with one administrator and many read-only consumers. It is not a clinical records system.

## Personas

Administrator: imports, authors, approves, publishes and maintains policies. Staff reader: accesses current approved outputs without installing PolicyLoop. Developer: extends templates, formats and automation using documented files and CLI.

## Positioning

PolicyLoop keeps policies as readable Markdown in an ordinary folder on one administrator's PC. It publishes only approved snapshots as read-only PDF or HTML to a separate staff folder, with no server, login or cloud API.

## 1.0 scope

Workspace creation/opening; collection schemas and defaults; searchable library; Markdown visual/source editing; assets; metadata; revision history and comparison; explicit approval; PDF and static HTML preview/publication; central theme editor and templates; dependency-aware batch rebuild; shared content and document references; review dashboard and CSV register; basic declarative automation and headless CLI; backup/restore; optional DOCX migration with review; Windows installer and offline operation.

## Lifecycle

New draft → in review → approved → published → superseded or withdrawn. Review is a local workflow, not independent sign-off. An existing published revision remains current while a new draft exists. Approval freezes content, metadata and substantive dependency hashes. Publish only approved snapshots. Presentation-only rebuilds retain content version, increment build ID and archive exact previous bytes. Changes to shared substantive clauses require reapproval of affected documents. Withdrawal removes current output after confirmation and preserves history. Rollback is an explicit new publication event, never history deletion.

## Core journeys

Create workspace → choose private source and separate staff output → configure collection/theme → create or import document → edit and preview → validate → approve → publish → verify local output → monitor review dates. Cloud sync is external and asynchronous; local publication is not proof of remote delivery.

## Non-goals for 1.0

Multi-user editing, server hosting, authentication/SSO, staff acknowledgements, electronic signatures, legal compliance certification, patient records, arbitrary Word layout fidelity, mandatory CrabMark, mobile apps, cloud API integration, executable user scripts by default. macOS/Linux are future targets unless separately validated.

## Success

A nontechnical administrator can create, revise and publish a policy without editing code; change a logo once and rebuild affected approved documents; restore history and recover from interrupted writes; staff see only the designated current outputs. All source remains readable without PolicyLoop.

## Operating Context

One administrator works on a Windows PC, offline, with a private source folder and a separate staff output folder. Users of the output are staff who read files in an existing cloud folder; PolicyLoop does not sync it, so local publication is not proof of remote delivery. The headless CLI and documented files are the developer surface. macOS and Linux are future targets unless separately validated.

## Brand Commitments

The name PolicyLoop is fixed. The deep teal around `#245b59` is provisional and open to refinement. No logo or other brand asset is binding yet.

## Evidence on Hand

No logo or brand asset has been supplied. Repository fixtures must stay synthetic; real clinic policies and patient data are never used (AGENTS.md).

## Product Principles

- Markdown is the source of truth; the visual editor is a lens, not a parallel format.
- Approval is not publication: only approved snapshots are published, and a draft is never visible to staff.
- Private source and staff output stay separate, and the source remains readable without PolicyLoop.
- The administrator is non-technical: plain language, explicit confirmations for destructive actions, and no code editing required.
- Local-first and offline by default: no mandatory server, cloud API or Office installation.

## Accessibility & Inclusion

WCAG AA contrast for body text and UI labels; visible focus rings; a skip link to main content; `prefers-reduced-motion` respected with instant transitions; review status never signalled by colour alone (text and icon accompany it); targets at least 24px, preferably 32px for primary toolbar controls.
