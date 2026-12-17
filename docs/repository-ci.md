# Repository CI

## Scope

`.github/workflows/ci.yml` checks the root Cargo workspace for formatting,
Clippy warnings, and test failures. It runs on pushes, pull requests, and
manual dispatch. It does not build Android or WebAssembly artifacts; those
jobs belong in a game's workflow once its platform requirements are set.

## Source download and Git object format

This repository uses Git's SHA-256 object format, so commit IDs are 64
characters. A standard checkout initialized with SHA-1 cannot fetch those
commit IDs. The CI workflow therefore downloads a GitHub source archive for
the exact `GITHUB_SHA` instead of using `actions/checkout`.

The workflow needs only `contents: read`. Its job has the source tree but no
Git metadata, so build and test steps must not depend on tags, commit history,
or commands that inspect `.git`. If a future job needs Git metadata, use a
verified SHA-256-aware checkout flow rather than reverting to a default
SHA-1 checkout.

## Rust toolchain

The job uses the stable Rust toolchain with `clippy` and `rustfmt`. It uses
`rustup` provided by the runner, installing it from the official Rustup
installer only if it is missing. The checks are:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Run it from GitHub Actions by selecting **Rust CI** and choosing **Run
workflow**. Repository commands and workspace guidance are in the root
[README](../README.md).
