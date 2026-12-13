# C++ example

Calls the Optipus C API (`crates/optipus-ffi/include/optipus.h`) from C++17.

```sh
cargo build --release -p optipus-ffi
# Linux / macOS
c++ -std=c++17 examples/cpp/main.cpp -Icrates/optipus-ffi/include \
    target/release/liboptipus_ffi.a -lpthread -ldl -lm -o optipus-cpp-example
./optipus-cpp-example
```

On Windows with MSVC, link `target\release\optipus_ffi.lib` and add
`ws2_32.lib userenv.lib ntdll.lib bcrypt.lib advapi32.lib synchronization.lib` (the usual Rust standard-library
dependencies). Expected output: `objects: 10000, visible: 2601, tested one by one: …`.
