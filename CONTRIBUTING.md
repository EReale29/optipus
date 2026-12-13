# Contributing to Optipus

Thank you for considering a contribution. Optipus is young: one person maintains it today, and
every well-scoped issue, test, fix or piece of documentation makes a real difference.

## Ways to help

- **Report a bug** with the [bug report form](https://github.com/EReale29/optipus/issues/new?template=bug_report.yml).
- **Propose a feature** with the [feature request form](https://github.com/EReale29/optipus/issues/new?template=feature_request.yml).
  For larger ideas, open a [Discussion](https://github.com/EReale29/optipus/discussions) first.
- **Pick an issue** labelled `good first issue` (small, well described) or `help wanted`
  (larger, the maintainer would welcome help). Comment on the issue before starting so work is
  not duplicated.
- **Measure.** Running `cargo run --release -p optipus --example city` on a low-end machine and
  posting the output in Discussions is genuinely useful.

Issues and discussions may be written in English or French.

## Development setup

```sh
git clone https://github.com/EReale29/optipus.git
cd optipus
cargo test --workspace
```

You need Rust 1.80 or newer (`rustup` installs it) with the `rustfmt` and `clippy` components.
The C++ and C# examples additionally need a C++17 compiler or the .NET 8 SDK. See the
[development guide](docs/development.md).

## Before opening a pull request

Run what CI runs:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

Then check that:

- New behaviour is covered by a test. Performance claims come with a reproducible measurement.
- Public items are documented (`missing_docs` is enabled).
- No new dependency is added without discussing it in the issue first. The core crates have
  zero dependencies on purpose; it is a feature, not an accident.
- No new `unsafe` in `optipus-cull`, `optipus-batch` or `optipus-cache` (they use
  `#![forbid(unsafe_code)]`). In `optipus-ffi`, every `unsafe` block has a `// SAFETY:` comment.
- The pull request title describes the change for users: it becomes the changelog entry.

## Commit messages and pull request titles

Use [Conventional Commits](https://www.conventionalcommits.org/): `feat(cull): add sphere test`,
`fix(cache): …`, `docs: …`, `test: …`, `ci: …`, `refactor: …`, `perf: …`, `chore: …`.
Pull request titles are checked automatically, because they become the squash-merge commit
and drive the version number and the changelog of releases.

## Review process

1. CI must pass (format, lint, tests on Windows, Linux and macOS, docs, security checks).
2. A maintainer reviews. Expect a first answer within a week; if not, ping in the PR.
3. Changes are requested or the PR is approved. Discussions stay about the code, never the person.
4. PRs are **squash-merged** into `main`. `main` is protected: no direct pushes, no force-pushes.

Decisions follow [GOVERNANCE.md](GOVERNANCE.md).

## Licensing of contributions

Unless you explicitly state otherwise, any contribution you intentionally submit for inclusion
in Optipus, as defined in the Apache-2.0 license, is dual licensed under MIT OR Apache-2.0,
without any additional terms or conditions. You keep your copyright.

## Code of Conduct

Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).
