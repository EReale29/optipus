# Development guide

## Toolchain

- Rust stable 1.80+ with `rustfmt` and `clippy`: `rustup component add rustfmt clippy`.
- Optional: a C++17 compiler and the .NET 8 SDK for the binding examples;
  [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) for the supply-chain check.

## Everyday commands

```sh
scripts/check.sh              # everything CI checks that runs locally
cargo test -p optipus-cull    # one crate
cargo run --release -p optipus --example city
```

## Code conventions

- `rustfmt.toml` (110 columns) and `cargo clippy -D warnings` are enforced in CI.
- Every public item has a doc comment (`missing_docs` warns, CI denies warnings in docs).
- Core crates use `#![forbid(unsafe_code)]`. In `optipus-ffi`, each `unsafe` block carries a
  `// SAFETY:` comment, and each `unsafe fn` a `# Safety` section.
- Prefer measurable changes: performance PRs include before/after numbers from the `city`
  example (or a new benchmark) and the machine they were measured on.
- No new dependency in the core crates without prior discussion.

## Tests

- Unit tests live in each module (`#[cfg(test)]`).
- Cross-checks against brute force or a reference model are the preferred style for
  data structures: they catch the bugs hand-picked cases miss.
- The C ABI is tested by `optipus-ffi`'s unit test and by building and running the C++ and C#
  examples in CI.

## Branches and releases

- `main` is protected; work happens on branches named `feat/…`, `fix/…`, `docs/…`, merged by
  squash after review and green CI.
- Pull request titles follow Conventional Commits and are checked by CI.
- Releases are prepared by release-please: it opens a release PR that bumps versions (`Cargo.toml`, `version.txt`) and
  updates `CHANGELOG.md` from the commit history; merging it tags `vX.Y.Z` and creates the
  GitHub release, whose assets (prebuilt C libraries for Windows, Linux and macOS) are built
  by the release workflow.

## Repository setup

`scripts/setup-github.sh` applies the repository settings (topics, labels, milestones,
discussions, branch protection). It is idempotent and meant for maintainers.
