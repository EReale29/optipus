# Roadmap

This roadmap states intent, not promises. Dates are deliberately absent: Optipus is maintained
on volunteer time. Each milestone has a matching
[GitHub milestone](https://github.com/EReale29/optipus/milestones) listing its issues.
Ideas and objections are welcome in [Discussions](https://github.com/EReale29/optipus/discussions).

Legend: **Done** exists on `main` and is tested · **Next** is being worked on · **Planned** is not started.

## 0.1 — Performance core

| Item | Status |
| --- | --- |
| Frustum and distance culling | Done |
| Loose grid with whole-cell accept/reject | Done |
| Draw-call batching by mesh and material | Done |
| Memory-budgeted LRU cache with pinning | Done |
| C API, C++ and C# examples | Done |
| Benchmarks with Criterion, tracked in CI | Planned |
| Sphere and oriented-box culling | Planned |
| First release on crates.io and docs.rs | Planned |

## 0.2 — First pixels

| Item | Status |
| --- | --- |
| wgpu renderer drawing the batches (instanced, one material system) | Planned |
| A demo scene runnable on a low-end Windows PC, with a frame-time overlay | Planned |
| Screen-size level-of-detail selection | Planned |
| Hardware survey: a list of low-end reference machines the demo is measured on | Planned |

## 0.3 — Existing engines

| Item | Status |
| --- | --- |
| C API covering batching and caching, not only culling | Planned |
| Unreal Engine plugin (C++) | Planned |
| Unity package (C#) | Planned |

## Later

- GPU-driven culling and occlusion culling (hierarchical depth buffer).
- Entity-component system, asset pipeline with on-disk cache, audio, input, physics integration.
- Linux and Steam Deck as first-class targets (they are already built in CI).
- An editor.

## Not planned

- Competing feature-for-feature with general-purpose engines. Optipus aims to be the best
  option for one constraint: modest hardware.
- Injecting into or modifying existing commercial games.
