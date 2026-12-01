# Contributing

Read AGENTS.md and the roadmap first. The desktop application is a Phase 0 spike.

## Phase 0 setup

1. Install Node 22.16.0, then run `npm install --global npm@10.9.2`. Install Rust via rustup, which reads `rust-toolchain.toml` and selects Rust 1.92.0. On Windows, install the MSVC C++ build tools and WebView2.
2. From the repository root, run `npm ci`, `npm test` and `npm run build`.
3. Run the locked Rust checks below. Use `npm run tauri -- dev` to launch the Windows spike. Use `npm run dev` for the browser-only spike.

```sh
cargo test --locked --manifest-path crates/core/Cargo.toml
cargo test --locked --manifest-path crates/format/Cargo.toml
node scripts/generate-spike-icon.mjs
cargo check --locked --manifest-path src-tauri/Cargo.toml
```

Foundation checks also run in CI. Run `npm run lint` for TypeScript and unused-code checks. For each manifest above, run `cargo fmt --manifest-path <manifest> -- --check` and `cargo clippy --locked --manifest-path <manifest> --all-targets -- -D warnings`.

The renderer spike uses Typst CLI 0.13.1. Its PDF checks and required Poppler tools are documented in the Phase zero GitHub Actions workflow.

Choose a task ID, create a focused branch, implement tests and a small change, update docs, and open a PR describing acceptance evidence, commands run, risks and remaining work. Do not mark incomplete tasks done. Prefer reviewable commits and conventional descriptive messages. Keep generated binaries, private workspaces, credentials and real organisational documents out of Git.

Use synthetic fixtures and Australian English for user-facing text. Respect the existing repository licence; review dependency licences before adding packages. Security issues involving real data should not be disclosed in public issues; contact the maintainer privately.

PR checklist: task ID, acceptance criteria, tests, data-loss/security considerations, docs, migration implications, known limitations. Architecture changes require an ADR.
