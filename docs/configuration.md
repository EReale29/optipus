# Configuration

Optipus has no configuration file: every setting is a constructor argument, so it is visible
in your code and in version control.

## Culling

| Setting | Where | Guidance |
| --- | --- | --- |
| Cell size | `LooseGrid::new(cell_size)` | Start at 2 to 4 times the size of a typical object. Too small: many cells to test. Too large: cells rarely fully inside or outside, so objects get tested one by one. Measure with `CullStats`: aim for `objects_tested` well below `visible`. |
| Depth convention | `Frustum::from_view_projection(m, depth)` | `DepthRange::ZeroToOne` for Direct3D, Vulkan, Metal, wgpu, and reversed-Z setups using 0..1; `NegativeOneToOne` for OpenGL. A wrong value moves the near plane. |
| Matrix layout | same | Column-major `[f32; 16]`. If your library is row-major (DirectXMath by default), transpose first. |
| Draw distance | `Frustum::with_max_distance(eye, forward, d)` | Replaces the far plane. A low-end quality preset can simply lower `d`. |

## Batching

| Setting | Where | Guidance |
| --- | --- | --- |
| `min_instances` | `Batcher` field | Batches smaller than this are listed by `small_batches()`, so you can draw them non-instanced if instancing has a fixed cost on your target GPU. Default 0. |
| `depth` | `DrawItem` | Any value that increases with distance: view-space depth or squared distance (cheaper, same order). |

## Caching

| Setting | Where | Guidance |
| --- | --- | --- |
| Budget | `MemoryCache::new(budget_bytes)` | Choose from the target machine's RAM, e.g. a fraction of what remains after the game's baseline. The budget counts the sizes you declare, not Rust allocations. |
| Declared size | `insert(key, value, bytes)` | Declare what matters: decoded size in RAM, or GPU size if the cache mirrors GPU resources. |
| Pinning | `pin` / `unpin` | Pin entries the GPU is still using; pins nest. |
