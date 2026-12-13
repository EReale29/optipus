# C# (.NET) example

Calls the Optipus C API through P/Invoke (.NET 8).

```sh
cargo build --release -p optipus-ffi
cp target/release/liboptipus_ffi.dylib examples/csharp/   # .so on Linux, optipus_ffi.dll on Windows
dotnet run --project examples/csharp
```

Expected output: `objects: 10000, visible: 2601, tested one by one: …`.
A Unity package with the same bindings is on the [roadmap](../../ROADMAP.md).
