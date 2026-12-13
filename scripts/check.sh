#!/usr/bin/env bash
# Runs locally what CI checks. Usage: scripts/check.sh [--no-examples]
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n== %s\n' "$1"; }

step "format";  cargo fmt --all --check
step "clippy";  cargo clippy --workspace --all-targets -- -D warnings
step "tests";   cargo test --workspace --all-targets && cargo test --workspace --doc
step "docs";    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
if command -v cargo-deny >/dev/null; then step "cargo-deny"; cargo deny check; fi

if [[ "${1:-}" != "--no-examples" ]]; then
  step "benchmark example"; cargo run --release -q -p optipus --example city
  target="${CARGO_TARGET_DIR:-target}"
  cargo build --release -q -p optipus-ffi
  if command -v c++ >/dev/null; then
    step "C++ example"
    out="$(mktemp -d)"
    extra=""; [[ "$(uname)" == "Linux" ]] && extra="-lpthread -ldl -lm"
    # shellcheck disable=SC2086
    c++ -std=c++17 -Wall -Wextra -Werror examples/cpp/main.cpp -Icrates/optipus-ffi/include \
      "$target/release/liboptipus_ffi.a" $extra -o "$out/cpp-example"
    "$out/cpp-example"
  fi
  if command -v dotnet >/dev/null; then
    step "C# example"
    out="$(mktemp -d)"
    dotnet build examples/csharp -c Release -o "$out" -v q --nologo >/dev/null
    cp "$target"/release/liboptipus_ffi.{so,dylib} "$out"/ 2>/dev/null || true
    DOTNET_ROLL_FORWARD=Major dotnet "$out/OptipusExample.dll"
  fi
fi
printf '\nAll checks passed.\n'
