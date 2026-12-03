---
name: PolicyLoop
description: Calm, precise desktop workspace for authoring, approving and publishing clinic policies on one administrator's PC.
colors:
  canvas-app: "#e8eef1"
  canvas-nav: "#f3f6f8"
  canvas-doc: "#fbfaf7"
  surface: "#ffffff"
  ink: "#1a2a32"
  ink-muted: "#52646c"
  brand: "#245b59"
  brand-strong: "#1a4543"
  brand-tint: "#dcebe9"
  accent: "#b07820"
  accent-ink: "#80520c"
  accent-tint: "#f6ecd9"
  danger: "#a12b25"
  danger-tint: "#f8e6e4"
  success: "#3d6b4f"
  success-tint: "#e2efe6"
  border: "#c5d0d5"
  border-strong: "#6b7e86"
typography:
  brand-hero:
    fontFamily: "Figtree Variable, Segoe UI Variable, Segoe UI, system-ui, sans-serif"
    fontSize: "2.5rem"
    fontWeight: 700
    lineHeight: 1.1
    letterSpacing: "-0.03em"
  screen-title:
    fontFamily: "Figtree Variable, Segoe UI Variable, Segoe UI, system-ui, sans-serif"
    fontSize: "1.5rem"
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "-0.015em"
  section-title:
    fontFamily: "Figtree Variable, Segoe UI Variable, Segoe UI, system-ui, sans-serif"
    fontSize: "1.0625rem"
    fontWeight: 600
    lineHeight: 1.3
  body-ui:
    fontFamily: "Figtree Variable, Segoe UI Variable, Segoe UI, system-ui, sans-serif"
    fontSize: "0.9375rem"
    fontWeight: 400
    lineHeight: 1.5
  caption:
    fontFamily: "Figtree Variable, Segoe UI Variable, Segoe UI, system-ui, sans-serif"
    fontSize: "0.8125rem"
    fontWeight: 400
    lineHeight: 1.4
  document-body:
    fontFamily: "Source Serif 4 Variable, Georgia, Palatino Linotype, serif"
    fontSize: "1.0625rem"
    fontWeight: 400
    lineHeight: 1.65
  source-code:
    fontFamily: "ui-monospace, Cascadia Code, Consolas, monospace"
    fontSize: "0.9375rem"
    fontWeight: 400
    lineHeight: 1.6
rounded:
  doc: "4px"
  control: "6px"
  md: "8px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "24px"
  xxl: "32px"
components:
  button-primary:
    backgroundColor: "{colors.brand}"
    textColor: "{colors.surface}"
    rounded: "{rounded.md}"
    padding: "9px 14px"
  button-primary-hover:
    backgroundColor: "{colors.brand-strong}"
  button-secondary:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.brand-strong}"
    rounded: "{rounded.md}"
    padding: "9px 14px"
  nav-item-active:
    backgroundColor: "{colors.brand-tint}"
    textColor: "{colors.brand-strong}"
    rounded: "{rounded.md}"
  chip-attention:
    backgroundColor: "{colors.accent-tint}"
    textColor: "{colors.accent-ink}"
    rounded: "{rounded.doc}"
  input:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
---

# PolicyLoop UI design system

**Audience:** anyone building or reviewing the desktop UI (people and coding agents).  
**Status:** Design contract for the in-code UI. The colour and type tokens above are normative; `src/tokens.css` implements them and `src/designTokens.test.ts` fails if they drift apart.  
**Scope:** the application only. Produced documents (PDF/HTML) take their colours and typography from the workspace theme YAML (see [CONFIGURATION.md](CONFIGURATION.md)), not from this file.  
**Language:** Australian English in all UI copy.

---

## 1. Product in one paragraph

PolicyLoop is a **local-first** desktop app for a **single administrator** who authors policies in Markdown, approves revisions, and publishes read-only PDF/HTML into a **separate staff folder**. Staff never use this app. It is not a clinical records system, not a multi-user CMS, and not a generic “AI dashboard.”

Success: a non-technical clinic admin can open a workspace, edit a policy, approve it, publish it, and change branding once without touching code.

---

## 2. What the shell replaced (do not regress)

The first build was a **pre-alpha control surface**: one long scrolling page of stacked fieldsets, `<details>` accordions, raw path inputs, and dozens of equally weighted buttons (workspace, backups, metadata, tables, governance, publication, import, themes…). The app shell now provides navigation and per-view panels; some panels still carry that density and are re-chunked as they are redesigned.

Problems to eliminate:

- No primary task hierarchy — everything looks equally important.
- No clear “where am I?” (library vs document vs publish vs settings).
- Engineering labels and jargon in the main flow (“experimental”, digest hashes, IPC-shaped actions).
- Document editing competes with recovery/ops controls on the same canvas.
- Flat grey system UI; no brand presence beyond a small heading.

**Keep functionally:** skip link, visible focus, reduced-motion respect, confirmation before destructive/governance actions, clear alerts for errors, Australian spelling.

---

## 3. Personas and what they see

| Persona | Uses this UI? | Needs |
| --- | --- | --- |
| Administrator | Yes — primary | Library, edit, approve, publish, theme, reviews, backup |
| Staff reader | No | Only published files in the staff folder (out of app scope) |
| Developer | Rarely | Prefer CLI; advanced/ops can be secondary surfaces |

Design for the administrator. Demote developer/recovery density.

---

## 4. Visual direction

### 4.1 Brand personality

Calm, precise, trustworthy — **clinic policy binder meets modern local app**. Quiet confidence, not startup hype. Feels like working on **paper documents** inside a clear tool chrome.

### 4.2 Colour

The frontmatter holds the final values; this table records each token's role. Strategy: **Restrained**: tinted neutrals, one deep teal for primary actions and the current selection, amber only for “needs attention”.

| Token | Role |
| --- | --- |
| `canvas-app` | Cool grey-blue app background (not flat pure white; not warm cream) |
| `canvas-nav` | Second neutral layer for the top bar, side navigation and hover rows, slightly lighter than the stage |
| `canvas-doc` | Near-white document surface with subtle warmth *only on the page*, like paper |
| `surface` | Form controls and secondary buttons |
| `ink` | Near-black blue-slate for body text |
| `ink-muted` | Secondary labels, helper text and placeholders |
| `brand` | Deep teal: primary buttons, current selection, focus ring, links |
| `brand-strong` | Darker teal: primary button hover, link and secondary-button text |
| `brand-tint` | Selected navigation item, pressed toggle, secondary-button hover |
| `accent` | Amber for “needs attention” (overdue review, duplicate ID): borders and graphics only |
| `accent-ink` | Text colour for anything amber (small amber text on the stage fails AA, so it uses this) |
| `accent-tint` | Background for attention chips and warning rows |
| `danger`, `danger-tint` | Destructive actions and blocking errors (alert boxes use both) |
| `success`, `success-tint` | “Published / saved” status only |
| `border` | Decorative hairline between regions; never the only cue that a control exists |
| `border-strong` | Borders of form controls and tables of data; at least 3:1 against the surfaces they sit on |

Contrast floors, enforced by `src/designTokens.test.ts`: body and label text at least 4.5:1 on every surface it sits on; control borders at least 3:1; amber text only as `accent-ink`.

**Avoid:** purple–indigo gradients, glow, glassmorphism, dark mode as default, terracotta-on-cream “AI brochure” look, dense newspaper hairline layouts.

### 4.3 Typography

Two families, chosen 2026-12-02 and self-hosted so the app works offline (ADR-014):

- **UI: Figtree** (variable, weight axis). A friendly geometric sans with tabular figures for IDs, dates and tables. It is open-licensed (OFL-1.1) and can be bundled with a GPL-3.0 repository; Satoshi and General Sans were rejected because their Fontshare terms are not an open font licence, and Source Sans 3 reads as a system default. Fallbacks: Segoe UI Variable, Segoe UI, system sans.
- **Document reading: Source Serif 4** (variable, weight axis, with italics) for the policy canvas only. It is designed for sustained reading and is also OFL-1.1. Fallbacks: Georgia, Palatino Linotype.
- **Source mode:** the system monospace stack (Cascadia Code, Consolas); not bundled.

These faces style the application, not published output: PDF and HTML typography comes from the workspace theme.

Fixed rem scale, ratio about 1.125–1.2 (a product UI does not use fluid type):

- App title / brand mark: 2.5rem on the welcome screen, 1.375rem in the top bar
- Screen title: 1.5rem semibold
- Section title: about 1.0625rem semibold
- Body UI: 0.9375rem (15px)
- Document body: 1.0625rem (17px), line-height 1.65, text measure about 70 characters (page 760px)
- Meta / captions: 0.75–0.8125rem muted
- Numbers in tables, IDs and paths use tabular figures

### 4.4 Shape and depth

- Corner radius: modest (6–10px controls; document page may be 0–4px)
- Shadows: almost none; one soft elevation for floating inspector or modal only
- **Default: no cards.** Borders/backgrounds only when they group an interactive task. Never card the hero/workspace open state.
- Dense toolbars OK in the editor; avoid pill clusters and stat strips.

### 4.5 Motion

2–3 intentional motions only:

1. Panel / inspector slide or fade (150–200ms)
2. Document mode switch (source ↔ visual) crossfade
3. Subtle saved/status confirmation (no bounce)

Respect `prefers-reduced-motion`: instant transitions.

---

## 5. Information architecture

### 5.1 App shell (always)

```
┌─────────────────────────────────────────────────────────────┐
│ Brand  Workspace name          Review due · Status   Account│
├──────────┬──────────────────────────────────────────────────┤
│          │  Context bar (document title · mode · dirty)     │
│  Nav     ├──────────────────────────────────────────────────┤
│  - Lib   │                                                  │
│  - Doc*  │              Main stage                          │
│  - Gov   │                                                  │
│  - Pub   │                                                  │
│  - Brand │                                                  │
│  - Ops   │                                                  │
│          │                                                  │
└──────────┴──────────────────────────────────────────────────┘
```

\* Doc is not a permanent nav item — it appears when a document is open, or the main stage replaces library.

**Primary nav (left, fixed, ~220px collapse to icons):**

1. **Library** — find and open documents  
2. **Reviews** — due / overdue dashboard  
3. **Publish** — stage, commit, rebuild (only when workspace open)  
4. **Brand & templates** — themes, templates, output profiles  
5. **Workspace** — open/create paths, collections (setup)  
6. **Tools** — import DOCX, backup/restore, recovery (secondary)

Top bar: **PolicyLoop** wordmark (brand-first), current workspace name, compact review badge, offline/local indicator (“On this PC”).

### 5.2 Screens

Design and build these as separate views (desktop, checked at 1280×800 and 1440×900). Do **not** invent mobile.

| Screen ID | Name | One job |
| --- | --- | --- |
| F1 | Welcome / no workspace | Choose or create private + staff folders |
| F2 | Library | Search, filter by collection, open/create document |
| F3 | Document — visual edit | Word-like editing with restrained toolbar |
| F4 | Document — source edit | Monospace Markdown + diagnostics |
| F5 | Document — metadata | Required fields, validation, unknown keys retained notice |
| F6 | Governance | Checkpoint, review, candidate, approve / return / withdraw |
| F7 | History & compare | Revision list + side-by-side or linediff |
| F8 | Publish | Plan → stage → seal → commit/resume (stepper) |
| F9 | Brand | Theme tokens + live sample preview (not a settings dump) |
| F10 | Reviews dashboard | Due/overdue list + export register |
| F11 | Tools — Import | DOCX review acceptance |
| F12 | Tools — Backup | Export / verify / restore |
| F13 | Empty / error / blocked states | Shared patterns |

Optional: F14 **Component picker** modal; F15 **Conflict / external edit** reconciliation.

---

## 6. Screen briefs (what each screen must show)

### F1 — Welcome

**Composition:** one calm composition, not a dashboard. Brand “PolicyLoop” is the strongest text. One short supporting line: e.g. “Author, approve and publish policies on this computer.”  

**Content budget (first viewport):** brand, one headline, one sentence, one CTA group (“Open workspace” / “Create workspace”), and a single quiet illustration or abstract of folders/documents (real metaphor, not purple blobs).

**Fields:** Private source folder, Staff output folder (visually separated — emphasise they must not overlap). Create needs workspace name.

**No:** stats, feature grids, marketing cards.

### F2 — Library

**Left or top:** collection filter + search (title, ID, path).  
**Main:** list or compact table — title, ID, collection, review status chip, modified.  
**Primary CTA:** New document (uses collection default template).  
**Secondary:** open, rename/move (advanced under “…”).

Selection opens the document in F3/F4. Duplicate ID warning is visible, not buried.

### F3 — Visual editor

**Layout:** toolbar (single row, wrap if needed) + page canvas centred on `canvas-app`.  

**Toolbar groups (left → right):** text styles (paragraph, H2–H3) · marks (bold, italic, strike, code, link) · lists · insert (table, image, component — opens popovers) · undo/redo · switch to Source.  

**Canvas:** looks like a single A4-ish page or continuous page with comfortable margins. Document title can appear as layout chrome if product generates title from metadata — clarify in UI as “Title from metadata”.

**Footer status:** Saved / Unsaved · Autosave on/off · “Unsupported syntax — use source” when blocked.

Unsupported features: disabled controls with tooltip (“Not available in visual mode”).

### F4 — Source editor

Same shell; monospace editor full width of main stage; optional right rail for diagnostics (validation errors as a list with jump-to if possible later).

### F5 — Metadata

Form, not a spreadsheet dump. Required fields marked. Protected fields (e.g. id) read-only with explanation. “Apply” is explicit; warn that YAML formatting may normalise. Show “Unknown fields preserved” trust message.

### F6 — Governance

**Stepper or vertical timeline:** Draft → Checkpoint → In review → Candidate → Approved.  

Each step: one primary button, short plain-language help. Actor name field labelled “Recorded as (local name — not a login)”.  

Danger actions (withdraw, supersede) use danger styling + confirm modal.  

Hide SHA digests behind “Technical details” disclosure.

### F7 — History

Two-pane: revision list | comparison. Restore as draft is secondary, confirmed.

### F8 — Publish

**Horizontal stepper:** Select approved revisions → Prepare → Stage artefacts → Seal & archive → Ready → Commit (or Resume).  

Show staff output path once, prominently. Block draft publishing with a clear empty/error state. PDF steps mention bundled Typst when available (“Using built-in Typst”) vs browse for executable (advanced).

### F9 — Brand

Split view: token controls (brand name, accent, type sizes, alert colours) | live preview of a sample policy page. One “Save theme” CTA. Inheritance/extends as advanced.

### F10 — Reviews

Simple list sorted by urgency. Chips: Overdue / Due soon / OK. Actions: open document, export CSV. No charts required for 1.0.

### F11–F12 — Tools

Wizard-style, fewer buttons visible at once. Import: review Markdown + warnings + accept/discard. Backup: destination → export → verify.

---

## 7. Interaction patterns (specify in components)

1. **Primary / secondary / tertiary / danger** button styles — one primary per view.  
2. **Confirm modal** for publish, withdraw, restore, overwrite risks.  
3. **Toast or inline status** for save success; **alert region** for failures (keep `role="alert"`).  
4. **Dirty document guard** when switching docs/closing workspace.  
5. **Empty states** with one sentence + one CTA.  
6. **Technical disclosure** (`Advanced`) for hashes, paths, journals.  
7. **Path picker** — prefer “Choose folder…” over raw path as the main control; show resolved path as text beneath.

---

## 8. Content & tone

- Australian English: organise, colour, favour, cancelled.  
- Plain language: “Approve this version” not “Finalise candidate digest”.  
- Local-first honesty: “Files stay on this PC”; never imply cloud sync success.  
- No emoji in chrome.  
- Pre-1.0 may show a discreet “Preview” badge — not “Pre-alpha · Local workspace” shouting in the hero.

---

## 9. Accessibility requirements (must be designed in)

- Skip to main content.  
- Visible focus rings (use brand colour, 2–3px).  
- Contrast: body text and UI labels WCAG AA minimum.  
- Do not rely on colour alone for review status (chip text + icon).  
- Hit targets ≥ 24px (prefer 32px for primary toolbar).  
- Logical tab order: nav → context → main → inspector.

---

## 10. Implementation checklist

Status is tracked in [ROADMAP.md](ROADMAP.md); nothing here is accepted until it is demonstrated there.

- [x] Final colour and type tokens recorded above and implemented in `src/tokens.css` (contrast and drift test: `src/designTokens.test.ts`)  
- [x] App shell with icon navigation, top bar and per-view stage  
- [ ] Screens F1–F13 checked at 1280×800 and 1440×900 (F1 and shell chrome restyled; remaining panels still dense)  
- [ ] Shared components: buttons, inputs, chips, list row, toolbar, stepper, modal, empty state, alert (button, input, chip and alert states done; modal and stepper remain)  
- [ ] Document editor toolbar + page canvas (visual + source)  
- [ ] Publish stepper happy path  
- [ ] One error / conflict example (external edit)  
- [ ] Controls marked 1.0 vs later  
- [ ] Spacing 4/8/12/16/24/32, nav width, max content width for doc (~720–760px text measure) applied throughout

---

## 11. Out of scope for this design pass

- Mobile / tablet layouts  
- Multi-user avatars, comments, @mentions  
- Marketing website  
- Custom illustration system beyond one welcome visual  
- Replicating every current engineering button on the home screen  

Ops/recovery commands may exist under **Tools → Advanced** as a structured list; they must not dominate F1–F3.

---

## 12. Reference constraints from product

- Private source ≠ staff output (show separation visually on F1 and F8).  
- Never imply drafts are visible to staff.  
- Approval ≠ publish.  
- Theme change rebuilds presentation of **approved** content.  
- Markdown remains the source of truth — visual editor is a lens, not a parallel file format.

---

## 13. Implementation note

Map these screens onto the existing Tauri/React panels (`WorkspacePanel`, editor, `GovernancePanel`, `PublicationPanel`, etc.). **Re-chunk** that functionality by task; do not 1:1 restyle the accordion stack.
