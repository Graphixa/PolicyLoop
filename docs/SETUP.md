# Developer setup

Pinned toolchains (P0-01). Use these exact versions for reproducible builds.

| Tool | Version |
|------|---------|
| Rust | 1.92.0 (`rust-toolchain.toml`) |
| Node | 26.14.0 (`.nvmrc`, `package.json` engines) |
| npm | 12.2.3 (`packageManager`) |
| Typst CLI | 0.13.1 candidate (release packaging; not committed) |

## Windows prerequisites

- MSVC C++ build tools
- WebView2 Runtime. The opt-in MSI configuration uses an offline installer strategy; clean-machine network-off acceptance remains outstanding. A bootstrapper alone is not offline evidence.
- PDF: trusted Typst executable selected by absolute path or bundled discovery; PATH alone does not configure the desktop renderer.

## Commands

From the repository root:

```text
npm ci
npm test
npm run build
cargo test --locked --manifest-path crates/format/Cargo.toml
cargo test --locked --manifest-path crates/core/Cargo.toml
node scripts/generate-spike-icon.mjs
cargo check --locked --manifest-path src-tauri/Cargo.toml
npm run tauri -- dev
```

Release packaging (Windows): supply a verified Typst directory to `scripts/build-windows-release.ps1` with matching SHA-256 and version (example Typst 0.13.1). After install, bundled renderer is typically `C:\Program Files\PolicyLoop\renderer\typst.exe`. See [RELEASE_READINESS.md](RELEASE_READINESS.md). Do not download renderers at application runtime.

## Licence inventory

Run `node scripts/licence-inventory.mjs` after `npm ci` and ensure Cargo lockfiles exist. Review [LICENCES.md](LICENCES.md) against the repository GPL-3.0 licence before adding dependencies.


## Additional engineering checks

Run from the repository root. These are desired checks; main currently does not enforce all of them and existing formatting/lint failures must be reported.

```text
cargo fmt --manifest-path crates/core/Cargo.toml -- --check
cargo fmt --manifest-path crates/format/Cargo.toml -- --check
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --locked --manifest-path crates/core/Cargo.toml --all-targets -- -D warnings
cargo clippy --locked --manifest-path crates/format/Cargo.toml --all-targets -- -D warnings
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

There is no root Cargo.toml, npm lint script or root Cargo workspace. npm run build includes TypeScript checking. Main CI currently uses npm install and unlocked Cargo commands; see [QUALITY.md](QUALITY.md). Browser-only npm run dev exercises the UI shell but cannot establish native IPC or desktop acceptance.
