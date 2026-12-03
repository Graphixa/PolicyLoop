# User stories

Each story is a release acceptance scenario. IDs map to roadmap tasks. Use synthetic fixtures only.

| ID | As a… I want… so that… | Acceptance criteria |
|---|---|---|
| US-01 | Administrator, create/open a workspace so I own my files | Choose folder; initialise schema; reopen offline; reject overlapping output root |
| US-02 | Administrator, organise policies by collection so I find them | Create collection, assign defaults, search title/ID/tag, detect duplicate IDs |
| US-03 | Author, edit visually so I need not learn Markdown | Edit headings, lists, tables, images; save .md; reopen with equivalent structure |
| US-04 | Technical author, edit source externally so I retain control | Source mode works; external change detected; no silent overwrite; unsupported blocks preserved or blocked |
| US-05 | Administrator, manage metadata so documents meet governance requirements | Required fields validated; review date shown; unknown keys retained |
| US-06 | Approver, freeze a revision so published content is controlled | Explicit approval creates immutable snapshot; draft cannot publish; new draft leaves current output intact |
| US-07 | Publisher, preview and publish so staff get the correct document | Actual PDF preview; publish approved revision to separate folder; manifest/hash recorded; no draft leakage |
| US-08 | Staff reader, access current policy without app | Current PDF opens in ordinary viewer; staff folder contains only intended outputs; ACL setup documented |
| US-09 | Administrator, change logo/colour/heading size once so branding stays consistent | Impact preview; rebuild affected approved snapshots; content version unchanged; old bytes archived |
| US-10 | Author, reuse shared clauses so content stays consistent | Resolve references; detect cycles/missing refs; substantive changes require reapproval |
| US-11 | Administrator, inspect history so I can trace changes | View content diff and publication history; restore as new draft; withdrawal preserves archive |
| US-12 | Administrator, monitor reviews so policies stay current | Due/overdue dashboard; CSV register reflects current publication and review status |
| US-13 | Administrator, automate repetitive work so publishing is efficient | Dry-run rule; trigger register export or backup; log outcome; retry without duplicate event |
| US-14 | Administrator, migrate Word policies so I avoid retyping | Optional DOCX import; extract assets; flag unsupported content; review before approval |
| US-15 | Administrator, recover from failure so I do not lose work | Simulated render/write interruption; previous output preserved or journal recovery; restore backup |
| US-16 | Developer, publish headlessly so I can schedule jobs | CLI validates/builds approved snapshot without GUI; nonzero exit on error; no secrets in logs |
| US-17 | Administrator, export portable content so I can leave the app | Markdown and assets readable externally; static HTML export; no proprietary container |
| US-18 | Administrator, install/update offline so I can operate locally | Clean Windows install; bundled core renderer; reopen existing workspace after migration; uninstall leaves user data |
| US-19 | Administrator, open the app to a Home dashboard so I see what needs me | Recent documents with state and version; needs-attention list (awaiting approval, review dates due, interrupted publishing, external changes); New policy and Open actions; no workspace shows Welcome with recent workspaces |
| US-20 | Author, work in tabs so I can move between policies | Several documents open as tabs; unsaved marker; close prompts on unsaved; Home pinned; keyboard shortcuts documented |
| US-21 | Administrator, see one clear next step per document so I cannot publish by accident | Primary action follows state (Send for approval, Approve, Publish, Create new draft); read-only states enforced; version increases only on publish; publish confirms version and staff folder |
| US-22 | Administrator, set and track review dates so policies stay current | Set review date from document or review list; overdue and due-soon groups with days; CSV register |
| US-23 | Administrator, see what staff see so I can verify publication | Published list from committed records; open file and show in folder; check staff folder reports differences without changing files |
