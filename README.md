<p align="center">
  <img src="assets/logo.svg" width="128" alt="Optipus logo: a round orange octopus whose arms end in small grid cells">
</p>

<h1 align="center">Optipus</h1>

<p align="center">
  A game engine, written in Rust, built to run demanding 3D games on modest PCs.
</p>

<p align="center">
  <a href="https://github.com/EReale29/optipus/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/EReale29/optipus/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/EReale29/optipus/actions/workflows/security.yml"><img alt="Security" src="https://github.com/EReale29/optipus/actions/workflows/security.yml/badge.svg"></a>
  <a href="#license"><img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue"></a>
  <img alt="Rust 1.80+" src="https://img.shields.io/badge/rust-1.80%2B-orange?logo=rust">
  <img alt="Status: pre-alpha" src="https://img.shields.io/badge/status-pre--alpha-red">
</p>

<p align="center"><a href="README.fr.md">Lire en français</a></p>

---

> [!IMPORTANT]
> **Optipus is at the very beginning.** It cannot draw a frame yet. What exists today is its
> performance core: visibility culling, draw-call batching and a memory-budgeted cache, with a
> C API used from C++ and C#. Everything else is planned, not built. See [what exists](#what-exists-today)
> and [what is planned](#planned).

## Vision

Most players do not own the hardware that recent 3D games are tuned for. Engines usually treat
low-end PCs as a last-minute settings preset. Optipus takes the opposite approach: **the cheap
path is the default path**, and every system is designed first to do less work.

Three principles guide every module:

1. **Decide in groups.** Test a whole region of the world once instead of every object in it.
2. **Only pay for what the player sees.** Skip work for anything outside the camera's view.
3. **Never compute twice what can be kept.** Keep results in memory, within a strict budget.

## The problem

On a low-end PC, the frame is often limited by the CPU before the GPU: deciding what to draw,
and issuing one draw call per object, costs more than drawing. A scene with 10 000 visible
objects means 10 000 visibility tests and 10 000 driver calls per frame if nothing groups them.
Optipus attacks that cost directly, and measures it.

## What exists today

| Crate | What it does | Status |
| --- | --- | --- |
| [`optipus-cull`](crates/optipus-cull) | Frustum and distance culling; a loose grid that accepts or rejects whole cells with one test | Implemented, tested |
| [`optipus-batch`](crates/optipus-batch) | Groups visible objects by mesh and material into instanced draw calls, front to back | Implemented, tested |
| [`optipus-cache`](crates/optipus-cache) | LRU cache bounded by a byte budget, with pinning and hit/miss statistics | Implemented, tested |
| [`optipus-ffi`](crates/optipus-ffi) | C API ([`optipus.h`](crates/optipus-ffi/include/optipus.h)) for the culling grid | Implemented, tested |
| [`optipus`](crates/optipus) | Facade crate re-exporting the above | Implemented |

All crates have **zero third-party dependencies** and the three core crates contain no `unsafe` code.

### Measured, not promised

`cargo run --release -p optipus --example city` builds a synthetic city of 250 000 objects and
flies a camera around it for 120 frames. Output on an Apple M2 laptop (8 GB), release build:

```text
objects: 250000
visible per frame:          9833
objects tested, brute force: 250000
objects tested, loose grid:  4534
cull time, brute force:      1.414 ms/frame
cull time, loose grid:       0.218 ms/frame
draw calls before batching:  9833
draw calls after batching:   192
```

The counts are deterministic. Timings vary with the machine; run it on yours. This is a
synthetic benchmark of the culling and batching stages only, not of a game.

## Planned

Nothing below exists yet. Order and scope are discussed in the [roadmap](ROADMAP.md).

- A renderer (on [wgpu](https://wgpu.rs/): Direct3D 12, Vulkan, Metal) that uses these stages.
- GPU-driven culling and occlusion culling (hierarchical depth buffer).
- Level-of-detail selection driven by screen size.
- An entity-component system, asset pipeline, audio, input, physics integration.
- Unreal Engine (C++) and Unity (C#) plugins exposing the core to existing projects.
- An editor, much later.

## Architecture

```text
          your game / engine (Rust, C++, C#)
                         │
              ┌──────────┴──────────┐
              │      optipus        │  facade crate
              └──┬───────┬───────┬──┘
                 │       │       │
     optipus-cull  optipus-batch  optipus-cache       optipus-ffi ── optipus.h ── C++ / C#
       (what?)        (how?)        (keep)               (C ABI over optipus-cull)
```

Per frame: **cull** the scene into a list of visible ids → **batch** them into instanced draw
calls → the renderer (planned) submits the batches. The **cache** holds resources across frames.
Details in [ARCHITECTURE.md](ARCHITECTURE.md).

## Installation

Optipus is not on crates.io yet (planned for the first release). Use it from Git:

```toml
[dependencies]
optipus = { git = "https://github.com/EReale29/optipus" }
```

Requirements: Rust 1.80 or newer. Windows is the primary target; Linux and macOS are built
and tested in CI too.

## Quick start

```rust
use optipus::cull::{Aabb, DepthRange, Frustum, LooseGrid, Vec3};
use optipus::batch::{Batcher, DrawItem};

let mut grid = LooseGrid::new(32.0); // cell size in world units
grid.insert(42, Aabb::new(Vec3::new(0.0, 0.0, -10.0), Vec3::new(2.0, 3.0, -8.0)));

// Every frame:
let frustum = Frustum::from_view_projection(&camera_view_proj, DepthRange::ZeroToOne);
let mut visible = Vec::new();
let stats = grid.query(&frustum, &mut visible);

let items: Vec<DrawItem> = visible.iter()
    .map(|&id| DrawItem { mesh: mesh_of(id), material: material_of(id), instance: id, depth: depth_of(id) })
    .collect();
let mut batcher = Batcher::new();
batcher.build(&items);
for batch in batcher.batches() {
    // one instanced draw: batch.mesh, batch.material,
    // instances batcher.instances()[batch.first..batch.first + batch.count]
}
```

From C++ or C#: see [`examples/cpp`](examples/cpp) and [`examples/csharp`](examples/csharp).
More in the [quick start guide](docs/quick-start.md).

## Documentation

- [Introduction](docs/introduction.md) · [Installation](docs/installation.md) · [Quick start](docs/quick-start.md) · [Configuration](docs/configuration.md)
- [Technical reference](docs/reference.md) · [Architecture](ARCHITECTURE.md) · [Examples](docs/examples.md)
- [FAQ](docs/faq.md) · [Troubleshooting](docs/troubleshooting.md) · [Development guide](docs/development.md)

API documentation: `cargo doc --workspace --open` (published to docs.rs with the first release).

## Roadmap

0.1 is the performance core (this). 0.2 brings the first renderer and a demo you can run; 0.3
the C++/C# plugins for Unreal and Unity. See [ROADMAP.md](ROADMAP.md) and the
[milestones](https://github.com/EReale29/optipus/milestones).

## Contributing

Optipus is small enough today that a first contribution can be read end to end in an evening.
Start with [CONTRIBUTING.md](CONTRIBUTING.md), then look at issues labelled
[`good first issue`](https://github.com/EReale29/optipus/labels/good%20first%20issue) or
[`help wanted`](https://github.com/EReale29/optipus/labels/help%20wanted). Questions and ideas go to
[Discussions](https://github.com/EReale29/optipus/discussions). Everyone follows the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Security

Report vulnerabilities privately, as described in [SECURITY.md](SECURITY.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option. Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as
above, without any additional terms or conditions.
