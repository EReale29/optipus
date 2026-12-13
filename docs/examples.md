# Examples

| Example | Language | Shows | Run |
| --- | --- | --- | --- |
| [`city`](../crates/optipus/examples/city.rs) | Rust | 250 000 objects, brute force vs loose grid, batching, with timings | `cargo run --release -p optipus --example city` |
| [`pipeline` test](../crates/optipus/tests/pipeline.rs) | Rust | cull → batch → cache over two frames | `cargo test -p optipus --test pipeline` |
| [`cpp`](../examples/cpp) | C++17 | the C API with RAII, from C++ | see its README |
| [`csharp`](../examples/csharp) | C# (.NET 8) | the C API through P/Invoke | see its README |

## Recipes

### A quality preset for low-end machines

```rust
let draw_distance = if low_end { 150.0 } else { 600.0 };
let frustum = Frustum::from_view_projection(&vp, DepthRange::ZeroToOne)
    .with_max_distance(camera_pos, camera_forward, draw_distance);
```

### Releasing GPU memory on eviction

```rust
match texture_cache.insert(path.clone(), texture, texture.byte_size()) {
    Ok(evicted) => for (_, old) in evicted { gpu.destroy_texture(old) },
    Err(InsertError::PinnedFull) => { /* draw with a lower mip or retry next frame */ }
    Err(InsertError::TooLarge) => { /* stream it instead of caching */ }
}
```

### Checking that culling pays off

```rust
let s = grid.query(&frustum, &mut visible);
debug_assert!(s.objects_tested <= s.visible * 2, "cell size probably too large: {s:?}");
```
