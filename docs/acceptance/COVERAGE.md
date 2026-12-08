# Acceptance coverage

Updated 8 December 2026. **All stories remain pending complete release acceptance.** Tests named below are partial evidence; src/app tests use a fake backend. Native Windows execution follows [WINDOWS_JOURNEY.md](WINDOWS_JOURNEY.md). Original requirements remain in [user_stories.md](../../user_stories.md).

| Story | Existing/recovery evidence | Remaining acceptance |
| --- | --- | --- |
| US-01 | workspace/path/locking tests; app Welcome | Native folder picking, reopen offline and separation |
| US-02 | collections/library tests; Library UI | Full collection/search/default journey |
| US-03 | editor round-trip/paste tests; native list paragraphs; representative source fixture | Complete visual tables/images, native save/reopen/layout |
| US-04 | hash/recovery and app conflict tests | External editor race and conflict handling in Windows |
| US-05 | metadata preservation/diagnostics tests | Native metadata/unknown-key journey |
| US-06 | approval/workflow tests; captured-dependency regression | Complete approval/draft isolation in Windows |
| US-07 | representative real Typst preview and HTML/PDF publish | Native discovery, preview viewer and publish wizard |
| US-08 | committed staff files/hash checks | Ordinary Windows PDF viewer and external ACL setup |
| US-09 | representative rebrand/archive test, dependency-change block | Complete branding controls, layout and Windows rebrand |
| US-10 | dependency cycles/pins/change checks; included-image journey | Full document-reference contract and UI acceptance |
| US-11 | revisions/comparison/candidate tests | Complete history/restore/withdraw workflow |
| US-12 | review dates and basic CSV tests | CSV current-publication/review fields and Windows dashboard |
| US-13 | automation dry-run/idempotency tests | Full desktop/CLI actions and native scheduling |
| US-14 | converter/import tests | DOCX fidelity, assets, sandboxing and Windows review |
| US-15 | controlled interruption tests; representative backup/restore/missing staff-file recovery | Real termination/disk-full/read-only and disaster recovery |
| US-16 | CLI tests and core publication | Real scheduled approved build and diagnostics |
| US-17 | ordinary Markdown/assets; complete backup verification | Portable expanded export/reimport with conversion report |
| US-18 | historical online MSI install; committed icons | Clean offline install/update/uninstall, signing, licences |
| US-19 | Home app tests | Native needs-attention/recent-document journey |
| US-20 | tabs/keyboard/focus tests | Native tab-close/unsaved and keyboard acceptance |
| US-21 | derived-state/version and contextual-action tests | Complete native lifecycle and publication confirmations |
| US-22 | review grouping tests | Complete native dates/dashboard/register journey |
| US-23 | Published and shell-boundary tests | Native viewer/reveal/check-folder acceptance |

## Broader authoring work

Images/tables remain Source-mode content. Paragraphs following a nested sublist remain explicitly rejected by the native model; paragraphs before substeps are supported. Exact-source visual entry can still refuse harmless normalisation. These are tracked M3 gaps, not completed user stories. Do not remove preservation guards to hide them.
