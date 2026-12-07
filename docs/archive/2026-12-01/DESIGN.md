> HISTORICAL SNAPSHOT — superseded guidance from main 7786d99. Evidence only; do not follow old instructions. See ../../README.md for current ownership.

# PolicyLoop UI design brief (for Figma)

**Audience:** UI design agent in Figma.  
**Status:** Replace the current temporary “engineering shell” UI. This document is the design contract, not a pixel dump of today’s screens.  
**Language:** Australian English in all UI copy.

---

## 1. Product in one paragraph

PolicyLoop is a **local-first** desktop app for a **single administrator** who authors policies in Markdown, approves revisions, and publishes read-only PDF/HTML into a **separate staff folder**. Staff never use this app. It is not a clinical records system, not a multi-user CMS, and not a generic “AI dashboard.”

Success: a non-technical clinic admin can open a workspace, edit a policy, approve it, publish it, and change branding once without touching code.

---

## 2. What exists today (do not copy)

The current build is a **pre-alpha control surface**: one long scrolling page of stacked fieldsets, `<details>` accordions, raw path inputs, and dozens of equally weighted buttons (workspace, backups, metadata, tables, governance, publication, import, themes…).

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

Define tokens (names matter more than exact hex; pick final values in Figma):

| Token | Role |
| --- | --- |
| `canvas-app` | Soft cool grey-blue app background (not flat pure white; not warm cream) |
| `canvas-doc` | Near-white document surface with subtle warmth *only on the page*, like paper |
| `ink` | Near-black blue-slate for body text |
| `ink-muted` | Secondary labels, helper text |
| `brand` | Deep teal (product already signals ~`#245b59` — refine, don’t go purple) |
| `brand-strong` | Darker teal for primary buttons / key focus |
| `accent` | Single restrained accent for “needs attention” (overdue review) — amber/ochre, not neon |
| `danger` | Clear red for destructive / blocking errors |
| `border` | Low-contrast hairline; avoid heavy card chrome |
| `success` | Muted green for “published / saved” status only |

**Avoid:** purple–indigo gradients, glow, glassmorphism, dark mode as default, terracotta-on-cream “AI brochure” look, dense newspaper hairline layouts.

### 4.3 Typography

Two families, purposeful:

- **UI:** distinctive geometric sans (not Inter/Roboto/Arial/system default). Candidates for Figma: *Figtree*, *Satoshi*, *General Sans*, or *Source Sans 3*.
- **Document reading:** readable serif or humanist face for the policy canvas only. Candidates: *Source Serif 4*, *Literata*, *Newsreader*.

Scale (suggest):

- App title / brand mark: large, restrained (hero of shell, not of every panel)
- Screen title: ~22–28px
- Section title: ~16–18px semibold
- Body UI: 14–15px
- Document body: 16–18px, generous line-height (~1.55–1.7)
- Meta / captions: 12–13px muted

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

### 5.2 Screens to design in Figma

Design these as separate frames (desktop 1280×800 and 1440×900). Do **not** invent mobile.

| Frame ID | Name | One job |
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

## 6. Screen briefs (what Figma must show)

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

## 10. Deliverables checklist for the Figma agent

- [ ] Cover page with brand direction and token sheet  
- [ ] App shell (expanded + collapsed nav)  
- [ ] Frames F1–F13 at 1440×900  
- [ ] Component library: buttons, inputs, chips, list row, toolbar, stepper, modal, empty state, alert  
- [ ] Document editor toolbar + page canvas (visual + source)  
- [ ] Publish stepper happy path  
- [ ] One dark-error / conflict example (external edit)  
- [ ] Annotation layer: which controls are 1.0 vs later  
- [ ] Redlines: spacing 4/8/12/16/24/32, nav width, max content width for doc (~720–760px text measure)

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

## 13. Handoff note

Implementers will map these frames onto the existing Tauri/React panels (`WorkspacePanel`, editor, `GovernancePanel`, `PublicationPanel`, etc.). Design should **re-chunk** that functionality, not 1:1 restyle the accordion stack.

