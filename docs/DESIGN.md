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
**Status:** Design tokens, accessibility floors, and visual direction below are normative; `src/tokens.css` implements them and `src/designTokens.test.ts` fails if they drift apart. Information architecture and screen specs are superseded by [UX_BRIEF.md](UX_BRIEF.md) (ADR-015) and [design-build-plan.md](design-build-plan.md); implementation status is tracked in [ROADMAP.md](ROADMAP.md).  
**Scope:** the application only. Produced documents (PDF/HTML) take their colours and typography from the workspace theme YAML (see [CONFIGURATION.md](CONFIGURATION.md)), not from this file.  
**Language:** Australian English in all UI copy.

---

## 1. Product in one paragraph

PolicyLoop is a **local-first** desktop app for a **single administrator** who authors policies in Markdown, approves revisions, and publishes read-only PDF/HTML into a **separate staff folder**. Staff never use this app. It is not a clinical records system, not a multi-user CMS, and not a generic “AI dashboard.”

Success: a non-technical clinic admin can open a workspace, edit a policy, approve it, publish it, and change branding once without touching code.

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


## Documentation ownership

This file retains the executable YAML design-token contract used by src/designTokens.test.ts. [The documentation map](README.md) distinguishes intended interaction design from current implementation and acceptance evidence. The Home/Library interface already exists; consult [STATUS.md](STATUS.md) before treating a design section as new implementation work.
