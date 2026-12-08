# Release readiness

PolicyLoop remains pre-alpha. Do not distribute an installer as production-ready until the roadmap gates have evidence.

## Windows packaging

The default Tauri configuration deliberately disables bundling. A release build must explicitly enable a Windows installer target, provide verified application icons, include a pinned Typst executable and licensed fonts, and supply an offline WebView2 installation strategy. Verify executable and font hashes, redistribution terms, installer signing and clean-machine installation without network access. Do not download dependencies at application runtime.

## Workspace versions

Schema 1 is the only supported workspace version. Opening rejects any schema version other than 1; no schema conversion is implemented. Preserve a verified portable backup before any future schema migration. Never edit the version number to bypass an unsupported schema error.

## Troubleshooting

- Save conflict: export working text, inspect the external saved version and reload only after preserving edits.
- Interrupted move: preserve both paths, compare hashes and resolve duplicate IDs before further governance actions.
- Publication conflict: inspect staff and archive hashes; never delete journals to bypass a conflict.
- Failed conversion: retain the original DOCX and review converter configuration.
- Unsupported visual syntax: use Markdown source mode.
- Backup verification failure: preserve the original workspace and do not restore the failed backup.

## Release gates

Record actual results for Windows offline installation, dependency licence review, traversal and malformed-input tests, crash/disk-full/read-only scenarios, keyboard accessibility, 250-document performance, and synthetic end-to-end approval/publication/restore. Record unresolved defects and maintainer decisions. Do not tag 1.0.0 until acceptance is established.

### Opt-in MSI build

Run `powershell -File scripts/build-windows-release.ps1 -TypstDirectory <dir> -TypstSha256 <64-hex> -TypstVersion 0.13.1` on a Windows build machine with Node 26.14.0, npm 12.2.3 and Rust 1.94.0. The override enables MSI bundling and embeds the WebView2 offline installer. The build machine itself may require network access. The script requires lockfiles, invokes the local Tauri CLI shim (not `npm run … --config`, which npm 12 misparses), and emits a SHA-256 sidecar for a single MSI. This is an experimental packaging path, not a signed release.

**Recorded build (2026-12-01):** `PolicyLoop_0.0.1_x64_en-US.msi` with sidecar SHA-256 `d76ff4326cc718679a016d405c015e5b0e08411f23393bf5131563dabe1cd2ad`. Maintainer **online** install succeeded and the desktop GUI opened. Clean-machine **offline** install, signing, font packaging review and icon verification remain outstanding.

### Bundled renderer staging
Windows release packaging requires an explicitly supplied local Typst distribution, independently verified SHA-256 and expected version. Supply `-TypstDirectory`, `-TypstSha256` and `-TypstVersion` to `scripts/build-windows-release.ps1`. The directory must contain `typst.exe` and its upstream `LICENSE`. No executable is downloaded by the script.

**Recorded install identity (2026-12-01):** after MSI install, `C:\Program Files\PolicyLoop\renderer\typst.exe` executes as `typst 0.13.1` and `renderer\LICENSE` is present. That recorded installation predates ADR-017/018. Current desktop discovery is automatic, with **Choose Typst location…** in Settings > General > Publishing and **Preview as PDF** in the document header. Native-window acceptance of this current path remains outstanding. Upstream third-party notices review and offline package/font acceptance remain required. Converter diagnostics may contain private source information and must not be sent to staff output.

## Current acceptance tracking

Use [the native Windows journey](acceptance/WINDOWS_JOURNEY.md) and [user-story coverage](acceptance/COVERAGE.md). Committed application icons now exist; do not treat the removed spike icon script as a current blocker. Retain offline installation, signing, licence/font review and real failure tests as open gates. Automated command-layer tests and real Typst compilation do not establish native-window or clean-machine acceptance.
