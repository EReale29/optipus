# Quick start

This walks through one frame: register objects, cull, batch. It takes about ten minutes.

## 1. Create a project

```sh
cargo new my-scene && cd my-scene
cargo add optipus --git https://github.com/EReale29/optipus
```

## 2. Register objects once

```rust
use optipus::cull::{Aabb, LooseGrid, Vec3};

let mut grid = LooseGrid::new(32.0); // a few times your typical object size
for (id, object) in world.iter().enumerate() {
    grid.insert(id as u32, Aabb::new(object.min, object.max));
}
```

When an object moves, call `insert` again with the same id; when it is destroyed, `remove`.

## 3. Cull every frame

```rust
use optipus::cull::{DepthRange, Frustum};

// Column-major view-projection matrix. With glam: camera.view_proj.to_cols_array()
let frustum = Frustum::from_view_projection(&view_proj, DepthRange::ZeroToOne);
let mut visible = Vec::new(); // keep it between frames to avoid allocating
visible.clear();
let stats = grid.query(&frustum, &mut visible);
println!("{} visible, {} tested one by one", stats.visible, stats.objects_tested);
```

## 4. Batch what is visible

```rust
use optipus::batch::{Batcher, DrawItem};

let items: Vec<DrawItem> = visible.iter().map(|&id| {
    let o = &world[id as usize];
    DrawItem { mesh: o.mesh, material: o.material, instance: id, depth: o.distance_to(camera) }
}).collect();

let mut batcher = Batcher::new(); // keep it between frames too
batcher.build(&items);
for b in batcher.batches() {
    let instances = &batcher.instances()[b.first as usize..(b.first + b.count) as usize];
    // upload `instances` transforms, then one instanced draw of b.mesh with b.material
}
```

## 5. Measure

Run the benchmark to see the effect on a large scene:

```sh
cargo run --release -p optipus --example city
```

Next: [configuration](configuration.md) and [examples](examples.md).
