# Architecture

This document describes Optipus as it exists on `main`. Planned parts are marked as such.

## Goals and constraints

- **Low-end hardware first.** Every stage must reduce CPU work, memory traffic or driver calls,
  and must be measurable.
- **Small, independent crates.** Each stage is usable alone, so existing engines can adopt one
  piece. The facade crate `optipus` re-exports them.
- **No dependencies in the core.** `optipus-cull`, `optipus-batch` and `optipus-cache` depend only
  on `std`. This keeps builds fast, audits trivial and the C API easy to ship.
- **No `unsafe` in the core.** Only `optipus-ffi` contains `unsafe`, at the C boundary.
- **Bring your own math.** Optipus uses a minimal `Vec3`/`Aabb` and plain `[f32; 16]`
  column-major matrices, so it converts cheaply to glam, nalgebra or any engine's types.

## Repository layout

```text
crates/
  optipus-cull/    visibility: Frustum, Containment, LooseGrid, Vec3, Aabb
  optipus-batch/   Batcher, DrawItem, Batch, BatchStats
  optipus-cache/   MemoryCache, CacheStats, InsertError
  optipus-ffi/     C ABI over optipus-cull; include/optipus.h
  optipus/         facade crate; examples/city.rs benchmark; tests/pipeline.rs
examples/
  cpp/             C++17 program using optipus.h
  csharp/          .NET 8 program using P/Invoke
docs/              user and developer documentation
scripts/           maintenance scripts (local checks, repository setup)
assets/            logo
```

The repository follows the Cargo workspace convention: each crate has its own `src/`, unit
tests live next to the code, and integration tests in `crates/optipus/tests/`.

## Frame data flow

```text
 world objects (id, Aabb)
          │  insert / move / remove: O(1) amortised
          ▼
     LooseGrid ── query(Frustum) ──► visible ids + CullStats
                                          │  your code maps id → (mesh, material, instance, depth)
                                          ▼
                                    Batcher::build ──► Batches + instance list + BatchStats
                                          │
                                          ▼
                          renderer submits one instanced draw per batch   (planned: 0.2)

     MemoryCache: resources reused across frames, evicted LRU within a byte budget
```

## optipus-cull

**Frustum.** Planes are extracted from the view-projection matrix (Gribb–Hartmann). The near
plane depends on the depth convention (`DepthRange::ZeroToOne` for Direct3D/Vulkan/Metal/wgpu,
`NegativeOneToOne` for OpenGL). `classify` tests the box's positive and negative vertices
against each plane and returns `Outside`, `Intersecting` or `Inside`. The test is
conservative: it never reports a visible box as `Outside`, but may keep a box just outside a
frustum corner, which costs one extra draw and never a missing object.

**LooseGrid.** Each object is stored once, in the cell containing its centre. Each cell keeps
the union of its members' boxes, which may extend past the cell ("loose"), so large objects are
neither duplicated nor missed. A query classifies each non-empty cell:

- `Outside`: every object in it is rejected with that single test;
- `Inside`: every object is accepted without being tested;
- `Intersecting`: objects are tested one by one.

Moving an object touches only its old and new cells. When an object leaves or shrinks, its
cell is marked dirty and its bounds are recomputed at the next query, only for dirty cells.

Trade-offs: a hash map of cells keeps memory proportional to occupied space (good for sparse
worlds) at the cost of hashing on updates. The cell size is the main tuning knob
(see [configuration](docs/configuration.md)).

## optipus-batch

`Batcher::build` copies the draw items into a reused buffer, sorts them by
`(material, mesh, depth)` and merges runs of equal `(material, mesh)` into `Batch`es. Sorting by
material first minimises pipeline/material switches; sorting by depth within a batch orders
instances front to back, which helps early depth rejection on the GPU. Buffers are kept between
frames, so steady-state frames do not allocate.

## optipus-cache

`MemoryCache<K, V>` is an LRU list stored in a slot vector (indices, not pointers, hence no
`unsafe`) plus a `HashMap<K, usize>`. Sizes are declared by the caller at insertion, so the
budget can track GPU or decoded sizes rather than Rust allocation sizes. Pinned entries are
skipped by eviction; insertions that cannot fit beside pinned entries fail with
`InsertError::PinnedFull` instead of silently exceeding the budget. Evicted entries are
returned so the caller can release resources they own.

## optipus-ffi

A thin C ABI over `optipus-cull`: an opaque `OptipusGrid*` handle, insert/remove/query, and a
`#[repr(C)]` stats struct. Every pointer is null-checked; every `unsafe` block documents its
invariants. The release profile uses `panic = "abort"`, so a Rust panic never unwinds into C++
or C#. The header is hand-written and kept in sync by the C++ example compiled in CI.

## Testing strategy

- Unit tests next to each module, including brute-force cross-checks (the grid must return
  exactly what testing every object returns) and a randomised comparison of the cache against
  a reference model.
- An integration test chaining cull → batch → cache.
- Doc tests in the facade crate.
- The C++ and C# examples are built and run in CI, which tests the C ABI from both languages.
