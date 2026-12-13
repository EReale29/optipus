# Introduction

Optipus is a game engine in its earliest stage, written in Rust, whose single design goal is
to make demanding 3D games run on modest PCs: integrated graphics, 4 to 8 GB of RAM, older
quad-core CPUs.

## What you can use today

Optipus does **not** render yet. Today it provides three building blocks you can use in your
own engine or game, from Rust, C++ or C#:

| Need | Use |
| --- | --- |
| Skip objects the camera cannot see, deciding whole regions at once | `optipus-cull` (`Frustum`, `LooseGrid`) |
| Turn thousands of visible objects into a few hundred draw calls | `optipus-batch` (`Batcher`) |
| Keep decoded resources in RAM within a fixed budget | `optipus-cache` (`MemoryCache`) |

## Who it is for

- Developers of indie and mid-size 3D games who want their game to run on low-end PCs.
- Engine programmers who want small, dependency-free, tested culling/batching/caching code.
- Anyone learning how these techniques work: each crate is a few hundred lines, documented.

## Where to go next

- [Installation](installation.md), then the [quick start](quick-start.md).
- [Configuration](configuration.md) to tune cell size, budgets and depth conventions.
- [Architecture](../ARCHITECTURE.md) to understand the design.
- [Roadmap](../ROADMAP.md) for what comes next.
