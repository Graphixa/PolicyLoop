# Developer setup

Pinned toolchains (P0-01). Use these exact versions for reproducible builds.

| Tool | Version |
|------|---------|
| Rust | 1.94.0 (`rust-toolchain.toml`) |
| Node | 26.14.0 (`.nvmrc`, `package.json` engines) |
| npm | 12.2.3 (`packageManager`) |
| Typst CLI | 0.13.1 candidate (release packaging; not committed) |

## Windows prerequisites

- MSVC C++ build tools
- WebView2 Runtime (the release override embeds an offline installer; verify clean-machine installation with networking disabled)
- Optional: Typst 0.13.1 at a vetted configured/bundled path or POLICYLOOP_TYPST; desktop discovery deliberately does not search PATH

## Commands

From the repository root:

```text
npm ci
npm test
npm run build
cargo test --locked --manifest-path crates/format/Cargo.toml
cargo test --locked --manifest-path crates/core/Cargo.toml
cargo test --locked --manifest-path src-tauri/Cargo.toml
cargo clippy --locked --manifest-path crates/core/Cargo.toml --all-targets -- -D warnings
node scripts/check-docs.mjs
npm run tauri -- dev
```

Release packaging (Windows): supply a verified Typst directory to `scripts/build-windows-release.ps1` with matching SHA-256 and version (example Typst 0.13.1). After install, bundled renderer is typically `C:\Program Files\PolicyLoop\renderer\typst.exe`. See [RELEASE_READINESS.md](RELEASE_READINESS.md). Do not download renderers at application runtime.

## Licence inventory

Run `node scripts/licence-inventory.mjs` after `npm ci` and ensure Cargo lockfiles exist. Review [LICENCES.md](LICENCES.md) against the repository GPL-3.0 licence before adding dependencies.

Note: `package.json` explicitly pins `@tiptap/pm` and `@tiptap/*` under `overrides` so Windows TypeScript builds do not resolve duplicate incompatible `@tiptap/core` versions.

## Required PDF acceptance run

For automated core acceptance, set POLICYLOOP_TYPST to an absolute path to the verified Typst 0.13.1 executable and POLICYLOOP_REQUIRE_TYPST=1, then run the core tests above. The representative policy PDF test fails rather than skipping when the renderer is required and missing. CI downloads pinned upstream distributions with recorded SHA-256 hashes; normal application startup never downloads a renderer.

The three Cargo manifests are independent. Use --locked for test/build commands. Rustfmt and Clippy are distinct checks; the inherited repository has compact files that do not yet satisfy a whole-tree rustfmt check. A test job named format is not formatting evidence. Native Tauri checks require the platform's build prerequisites; Linux core/format acceptance does not prove Windows desktop operation.
