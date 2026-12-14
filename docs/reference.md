# Technical reference

The authoritative reference is the API documentation generated from the code:

```sh
cargo doc --workspace --no-deps --open
```

It will be published on docs.rs with the first crates.io release. This page summarises the
public API and the C ABI.

## optipus-cull

| Item | Kind | Summary |
| --- | --- | --- |
| `Vec3` | struct, `repr(C)` | `new`, `splat`, `ZERO`, `dot`, `scale`, `min`, `max`, `length`, `normalized`, `+`, `-` |
| `Aabb` | struct, `repr(C)` | `new(a, b)`, `from_center_half_extents`, `center`, `union`, `is_empty`, `EMPTY` |
| `Plane` | struct | `normal`, `d`, `distance(p)` |
| `DepthRange` | enum | `ZeroToOne`, `NegativeOneToOne` |
| `Frustum` | struct | `from_view_projection(&[f32; 16], DepthRange)`, `with_max_distance`, `classify(&Aabb) -> Containment`, `classify_sphere(Vec3, f32) -> Containment`, `intersects` |
| `Containment` | enum | `Outside`, `Intersecting`, `Inside` |
| `LooseGrid` | struct | `new(cell_size)`, `insert(id, aabb)`, `remove(id)`, `query(&Frustum, &mut Vec<u32>) -> CullStats`, `len`, `is_empty`, `cell_size` |
| `CullStats` | struct | `cells_tested`, `cells_rejected`, `cells_accepted`, `objects_tested`, `visible` |

Complexity: `insert`/`remove` O(1) amortised (O(k) in the cell's population for removal);
`query` O(non-empty cells + objects in intersecting cells + visible objects).

`classify_sphere(center, radius)` tests a bounding sphere against all six normalized planes.
Use a finite center and a finite, nonnegative radius (zero tests a point). A plane distance
below `-radius` rejects the sphere; every distance at least `radius` means it is inside;
otherwise it intersects. External tangency remains visible. As with box classification,
the test is conservative near frustum corners and can keep spheres that are actually outside.

## optipus-batch

| Item | Kind | Summary |
| --- | --- | --- |
| `DrawItem` | struct | `mesh`, `material`, `instance`, `depth` |
| `Batch` | struct | `mesh`, `material`, `first`, `count` |
| `Batcher` | struct | `new`, `build(&[DrawItem]) -> BatchStats`, `batches`, `instances`, `small_batches`, field `min_instances` |
| `BatchStats` | struct | `items`, `batches`, `material_switches` |

Complexity: `build` O(n log n) in the number of items.

## optipus-cache

| Item | Kind | Summary |
| --- | --- | --- |
| `MemoryCache<K, V>` | struct | `new(budget)`, `insert(k, v, bytes) -> Result<Vec<(K, V)>, InsertError>`, `get`, `contains`, `remove`, `pin`, `unpin`, `len`, `used`, `budget`, `stats`, `reset_stats` |
| `CacheStats` | struct | `hits`, `misses`, `evictions` |
| `InsertError` | enum | `TooLarge`, `PinnedFull` |

Complexity: `get`, `insert` (excluding evictions), `remove`, `pin`, `unpin` are O(1) on
average. `insert` also sums pinned sizes, O(entries); acceptable for resource caches with
hundreds to thousands of entries, and listed as an optimisation issue.

## C ABI (`optipus.h`)

| Function | Returns | Notes |
| --- | --- | --- |
| `optipus_grid_new(float cell_size)` | `OptipusGrid*` | NULL if `cell_size` is not positive and finite |
| `optipus_grid_free(OptipusGrid*)` | — | NULL ignored |
| `optipus_grid_insert(grid, id, const float min[3], const float max[3])` | `bool` | false on NULL; existing id moves |
| `optipus_grid_remove(grid, id)` | `bool` | false if absent or NULL |
| `optipus_grid_query(grid, const float vp[16], bool depth_zero_to_one, uint32_t* out, size_t cap, OptipusCullStats* stats)` | `size_t` written | `stats->visible` > return value means `out` was too small |
| `optipus_version()` | `const char*` | static string |

Threading: a grid handle must be used from one thread at a time. Panics abort the process in
release builds.
