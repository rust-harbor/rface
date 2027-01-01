# Contributing to rface

Issues and pull requests are welcome. The public API is not stable yet.

This file is the contributor guide for the `rface` repository. Product shape lives in [`README.md`](README.md).

## Before you start

- Rust 1.88 or newer.
- The repository is a Cargo workspace. Library crates live under `crates/` and use the `rface-*` prefix.
- License of every contribution: MIT OR Apache-2.0.
- Language of code, comments, crate READMEs, and pull request text: English.

Clone the repository, then from the root:

```bash
cargo check --workspace
```

## Checks before a commit

Run these commands from the repository root and fix every failure before you commit:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

If `cargo fmt --all -- --check` fails, format the tree with `cargo fmt --all` and run the check again.

A change that touches a gallery or browser WASM also needs a local open of that gallery. Confirm the widget, theme, and keyboard path the change claims to support.

The same checks run on GitHub for every pull request.

Do not commit a red tree. Do not skip Clippy warnings.

## Pull requests

1. Open an issue for a bug, a widget, or a documentation change when the change is larger than a small fix.
2. Branch from the default branch.
3. Keep the pull request focused. One behavior change is easier to review than a mixed dump.
4. Describe what changed, why, and how you checked it.
5. Wait for review. Do not merge your own unreviewed work into the default branch.

A new crate enters the workspace only with its first real code. A new stack is a new adapter crate. Widget behavior stays in the headless core. Adapters stay thin.

## What belongs in a change

- Match the existing crate layout and public names in [`README.md`](README.md).
- Keep `rface-core` free of Leptos, Dioxus, Yew, HTML rendering, the DOM, CSS, and tokens.
- Put look in `rface-tokens` and `rface-styles`. Adapters read `var(--rface-*)` and do not hardcode colors.
- Add or update tests with the code.
- Update the crate README when the public contract of that crate changes.

Galleries under `examples/` are workspace members. They are not published to crates.io.

## What stays out of git

- Secrets, tokens, and local environment files.
- Build output: `target/`, `dist/`, `pkg/`.
- crates.io publish and GitHub Pages deploy, unless a maintainer asks for that step.

`publish = false` stays on the workspace until a maintainer starts a release.

## Questions

Open an issue. For a security report, do not file a public issue with exploit detail; contact a maintainer privately.
