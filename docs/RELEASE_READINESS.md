# Release readiness

PolicyLoop remains pre-alpha. Do not distribute an installer as production-ready until the roadmap gates have evidence.

## Windows packaging

The default Tauri configuration deliberately disables bundling. A release build must explicitly enable a Windows installer target, provide verified application icons, include a pinned Typst executable and licensed fonts, and supply an offline WebView2 installation strategy. Verify executable and font hashes, redistribution terms, installer signing and clean-machine installation without network access. Do not download dependencies at application runtime.

## Workspace versions

Schema 1 is the only supported workspace version. Migration planning rejects all other version pairs; no conversion is performed. Preserve a verified portable backup before any future schema migration. Never edit the version number to bypass an unsupported schema error.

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

Run `powershell -File scripts/build-windows-release.ps1` on a Windows build machine. The override enables MSI bundling and embeds the WebView2 offline installer. The build machine itself may require network access. The script requires lockfiles and pinned toolchain versions, and emits a SHA-256 sidecar for a single MSI. This is an experimental packaging path, not a signed release. Typst and font redistribution, bundled renderer discovery, icon verification and clean-machine acceptance remain outstanding.

### Bundled renderer staging
Windows release packaging requires an explicitly supplied local Typst distribution, independently verified SHA-256 and expected version. Supply `-TypstDirectory`, `-TypstSha256` and `-TypstVersion` to `scripts/build-windows-release.ps1`. The directory must contain `typst.exe` and its upstream `LICENSE`. No executable is downloaded by the script. Installer smoke tests, upstream third-party notices review and offline package/font acceptance remain required. Converter diagnostics may contain private source information and must not be sent to staff output.
