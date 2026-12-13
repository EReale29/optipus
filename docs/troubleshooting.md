# Troubleshooting

## Objects disappear at the edges of the screen

- Check the matrix layout: `from_view_projection` expects **column-major**. Transpose row-major
  matrices (DirectXMath's default) first.
- Check the depth convention: OpenGL projections need `DepthRange::NegativeOneToOne`.
- Check the bounds: the `Aabb` must enclose the object in **world** space, including animation.

## Everything is visible / culling saves nothing

- With an identity or wrong matrix, the frustum is not your camera's. Print `CullStats`.
- If `objects_tested` is close to the total, the cell size is too large for your scene; if
  `cells_tested` is huge, it is too small. See [configuration](configuration.md).

## Linking the C library fails

- *Undefined symbols such as `__imp_WSAStartup`, `__imp_WaitOnAddress` or `pthread_*`*: link the system libraries listed
  in [installation](installation.md#c-and-c).
- *Library not found at run time (C#)*: put `optipus_ffi.dll` / `.so` / `.dylib` next to the
  executable, or set `PATH` / `LD_LIBRARY_PATH` / `DYLD_LIBRARY_PATH`.
- *`.NET` says a framework is missing*: the example targets .NET 8; install it or run with
  `DOTNET_ROLL_FORWARD=Major` on a newer runtime.

## `MemoryCache::insert` returns `PinnedFull`

Too much of the budget is pinned. Unpin resources the GPU no longer uses (pins nest: each `pin`
needs an `unpin`), or raise the budget.

## Still stuck?

Open a [Discussion](https://github.com/EReale29/optipus/discussions) with your platform, Rust
version, and the smallest code that shows the problem.
