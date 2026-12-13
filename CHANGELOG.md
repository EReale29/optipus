# Changelog

All notable changes are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/). Before 1.0, minor versions may break the API.

## [Unreleased]

### Added

- `optipus-cull`: `Frustum` built from a column-major view-projection matrix (Direct3D/Vulkan and
  OpenGL depth ranges), `Containment` classification of boxes, distance culling with
  `with_max_distance`, and `LooseGrid`, a loose uniform grid that accepts or rejects whole cells.
- `optipus-batch`: `Batcher`, grouping draw items by material and mesh into instanced batches,
  instances ordered front to back.
- `optipus-cache`: `MemoryCache`, a least-recently-used cache bounded by a byte budget, with
  pinning, eviction reporting and statistics.
- `optipus-ffi`: C API and `optipus.h` header for the culling grid; C++ and C# examples.
- `optipus`: facade crate and the `city` benchmark example.
