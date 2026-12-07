# Documentation ownership

Updated 8 December 2026. This map distinguishes intended requirements, current observations and historical evidence.

| Document | Owns |
| --- | --- |
| [PRODUCT.md](PRODUCT.md) | Product scope, personas and intended lifecycle outcomes |
| [DESIGN.md](DESIGN.md) | Intended user journeys, interaction states and accessibility |
| [design/VISUAL_REFERENCE.md](design/VISUAL_REFERENCE.md) | Visual direction and design-tool deliverables |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Existing boundaries and explicitly proposed technical direction |
| [DECISIONS.md](DECISIONS.md) | Accepted, proposed and superseded architecture decisions |
| [DOCUMENT_FORMAT.md](DOCUMENT_FORMAT.md) | Content authority, syntax and stage-specific capability contract |
| [STATUS.md](STATUS.md) | Dated implementation observations, known gaps and evidence |
| [ROADMAP.md](ROADMAP.md) | Prioritised future work and acceptance criteria |
| [SETUP.md](SETUP.md) | Tools and developer commands |
| [QUALITY.md](QUALITY.md) | Verification expectations and interpretation of evidence |
| [RELEASE_READINESS.md](RELEASE_READINESS.md) | Packaging instructions, evidence and release gates |
| [USER_GUIDE.md](USER_GUIDE.md) | Current user entry point and operating limitations |

[User stories](../user_stories.md) retain their US identifiers as acceptance scenarios. Configuration, desktop workflow, scheduling and backup guides describe specialised operations; they do not expand the format contract or establish release readiness.

## Status vocabulary

- **Implemented:** a named code path exists. It may still be incomplete.
- **Verified:** a specified check ran successfully on an identified commit/platform.
- **Desktop-validated:** the actual application journey was exercised on a recorded platform.
- **Accepted:** the requirement's complete acceptance evidence has been reviewed.
- **Planned:** intended behaviour requiring implementation or validation.
- **Superseded / historical:** retained context, not active instructions.

Do not use “supported” without identifying the stage: parse, visual editing, preservation, preview, approval, HTML, PDF or interchange.

## Resolve conflicts

Explicit user scope takes priority over roadmap ordering. Accepted decisions and product invariants govern implementation; current behaviour is established by code and evidence, not by aspirational prose. STATUS records defects rather than authorising them. DESIGN describes the intended experience rather than the current controls.

When code contradicts a contract, document and fix the discrepancy or propose a decision change. Do not silently redefine the contract to match a bug. An unresolved product conflict belongs in a decision request; an obsolete progress note does not override current requirements.

Update the owning document when changing a contract and update STATUS when the evidence changes. Avoid duplicating capability claims in every guide. [Archive](archive/README.md) files must not be included in routine agent reading.
