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
| `Frustum` | struct | `from_view_projection(&[f32; 16], DepthRange)`, `with_max_distance`, `classify(&Aabb) -> Containment`, `intersects` |
| `Containment` | enum | `Outside`, `Intersecting`, `Inside` |
| `LooseGrid` | struct | `new(cell_size)`, `insert(id, aabb)`, `remove(id)`, `query(&Frustum, &mut Vec<u32>) -> CullStats`, `len`, `is_empty`, `cell_size` |
| `CullStats` | struct | `cells_tested`, `cells_rejected`, `cells_accepted`, `objects_tested`, `visible` |

Complexity: `insert`/`remove` O(1) amortised (O(k) in the cell's population for removal);
`query` O(non-empty cells + objects in intersecting cells + visible objects).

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

Complexity: `get`, `remove`, `pin` and `unpin` are O(1) on average. `insert` is O(1) on
average when no eviction is needed: pinned bytes are tracked incrementally instead of
scanning entries. Eviction additionally walks LRU candidates until enough unpinned memory
has been freed. Nested pins count an entry's bytes once; replacement and removal update
the same counter.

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
