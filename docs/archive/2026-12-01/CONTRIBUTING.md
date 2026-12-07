> HISTORICAL SNAPSHOT — superseded guidance from main 7786d99. Evidence only; do not follow old instructions. See ../../README.md for current ownership.

# Contributing

Read AGENTS.md and the roadmap first. Use the pinned toolchains and commands in [docs/SETUP.md](docs/SETUP.md).

Choose a task ID, create a focused branch, implement tests and a small change, update docs, and open a PR describing acceptance evidence, commands run, risks and remaining work. Do not mark incomplete tasks done. Prefer reviewable commits and conventional descriptive messages. Keep generated binaries, private workspaces, credentials and real organisational documents out of Git.

Use synthetic fixtures and Australian English for user-facing text. Respect the existing repository licence; run `node scripts/licence-inventory.mjs` and review [docs/LICENCES.md](docs/LICENCES.md) before adding packages. Security issues involving real data should not be disclosed in public issues; contact the maintainer privately.

PR checklist: task ID, acceptance criteria, tests, data-loss/security considerations, docs, migration implications, known limitations. Architecture changes require an ADR.

