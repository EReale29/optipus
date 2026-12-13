# Optipus — notes for AI coding assistants

This file orients Claude Code and similar tools working in this repository. Humans should read
CONTRIBUTING.md and ARCHITECTURE.md first; this file does not replace them.

## What this is

A pre-alpha game engine in Rust focused on low-end PCs. Today: `optipus-cull` (frustum, loose
grid), `optipus-batch` (draw batching), `optipus-cache` (byte-budgeted LRU), `optipus-ffi`
(C ABI + `include/optipus.h`), `optipus` (facade, `examples/city.rs`, `tests/pipeline.rs`).
There is no renderer yet. Never describe planned features as existing.

## Commands

- Full local check: `scripts/check.sh` (fmt, clippy -D warnings, tests, docs, examples).
- Tests: `cargo test --workspace`. Benchmark: `cargo run --release -p optipus --example city`.
- C API: `cargo build --release -p optipus-ffi`, then see `examples/cpp` and `examples/csharp`.

## Rules

- Zero third-party dependencies in the core crates. Ask before adding any dependency.
- `#![forbid(unsafe_code)]` in core crates. In `optipus-ffi`, every `unsafe` block needs a
  `// SAFETY:` comment and every `unsafe fn` a `# Safety` section; null-check all pointers.
- When changing the C ABI, update `include/optipus.h`, `docs/reference.md`, and both examples.
- Every public item gets a doc comment. Prefer tests that cross-check against brute force or a
  reference model.
- Performance claims must come from a command anyone can run; state the machine used.
- Commits and PR titles: Conventional Commits; PR titles become changelog entries (release-please).
Do not edit `CHANGELOG.md` or versions by hand.
- Documentation is in English; `README.fr.md` mirrors the README in French — keep both in sync.
