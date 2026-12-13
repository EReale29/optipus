# Installation

## Rust

Requirements: Rust **1.80+** (install with [rustup](https://rustup.rs/)).

Optipus is not on crates.io yet. Depend on the Git repository, pinning a commit or tag for
reproducible builds:

```toml
[dependencies]
optipus = { git = "https://github.com/EReale29/optipus", tag = "v0.1.0" }
# or only one stage:
optipus-cull = { git = "https://github.com/EReale29/optipus" }
```

## C and C++

```sh
git clone https://github.com/EReale29/optipus.git
cd optipus
cargo build --release -p optipus-ffi
```

This produces, in `target/release/`:

| Platform | Static library | Shared library |
| --- | --- | --- |
| Windows (MSVC) | `optipus_ffi.lib` | `optipus_ffi.dll` (+ `optipus_ffi.dll.lib`) |
| Linux | `liboptipus_ffi.a` | `liboptipus_ffi.so` |
| macOS | `liboptipus_ffi.a` | `liboptipus_ffi.dylib` |

Add `crates/optipus-ffi/include` to your include path and link the library. When linking the
static library, also link the system libraries Rust's standard library needs:
`ws2_32 userenv ntdll bcrypt advapi32 synchronization` on Windows, `pthread dl m` on Linux. See
[`examples/cpp`](../examples/cpp).

## C# (.NET)

Build the shared library as above, place it next to your executable (or in a path the loader
searches), and declare the functions with `DllImport`. A complete program is in
[`examples/csharp`](../examples/csharp). Requires .NET 8 or newer.

## Supported platforms

| Platform | Status |
| --- | --- |
| Windows 10/11 x86_64 (MSVC) | Primary target, built and tested in CI |
| Linux x86_64 | Built and tested in CI |
| macOS (Apple Silicon) | Built and tested in CI |
| Other Rust targets | Expected to work (no platform code), not tested |
