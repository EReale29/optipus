//! A synthetic city of 250 000 objects seen by a moving camera. Compares testing every object
//! against the frustum with the loose grid, then batches the visible objects.
//!
//! Run with `cargo run --release -p optipus --example city`. Timings depend on your machine;
//! the counts (objects tested, draw calls) do not.

use std::time::Instant;

use optipus::batch::{Batcher, DrawItem};
use optipus::cull::{Aabb, DepthRange, Frustum, LooseGrid, Vec3};

const SIDE: i32 = 500; // 500 x 500 objects, 4 m apart: a 2 km square
const MESHES: u32 = 24;
const MATERIALS: u32 = 8;

/// Column-major right-handed look-at * perspective (depth 0..1), enough for a demo.
fn view_proj(eye: Vec3, target: Vec3, fov_y: f32, aspect: f32, near: f32, far: f32) -> [f32; 16] {
    let f = (target - eye).normalized();
    let up = Vec3::new(0.0, 1.0, 0.0);
    let s = Vec3::new(f.y * up.z - f.z * up.y, f.z * up.x - f.x * up.z, f.x * up.y - f.y * up.x).normalized();
    let u = Vec3::new(s.y * f.z - s.z * f.y, s.z * f.x - s.x * f.z, s.x * f.y - s.y * f.x);
    let view = [
        s.x,
        u.x,
        -f.x,
        0.0, //
        s.y,
        u.y,
        -f.y,
        0.0, //
        s.z,
        u.z,
        -f.z,
        0.0, //
        -s.dot(eye),
        -u.dot(eye),
        f.dot(eye),
        1.0,
    ];
    let t = 1.0 / (fov_y * 0.5).tan();
    let a = far / (near - far);
    let proj = [t / aspect, 0.0, 0.0, 0.0, 0.0, t, 0.0, 0.0, 0.0, 0.0, a, -1.0, 0.0, 0.0, a * near, 0.0];
    let mut m = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            m[c * 4 + r] = (0..4).map(|k| proj[k * 4 + r] * view[c * 4 + k]).sum();
        }
    }
    m
}

fn main() {
    let mut boxes = Vec::new();
    let mut grid = LooseGrid::new(32.0);
    for x in 0..SIDE {
        for z in 0..SIDE {
            let h = 1.0 + ((x * 7 + z * 13) % 10) as f32;
            let b = Aabb::new(
                Vec3::new(x as f32 * 4.0, 0.0, z as f32 * 4.0),
                Vec3::new(x as f32 * 4.0 + 2.0, h, z as f32 * 4.0 + 2.0),
            );
            grid.insert(boxes.len() as u32, b);
            boxes.push(b);
        }
    }
    println!("objects: {}", boxes.len());

    let frames = 120;
    let (mut brute_time, mut grid_time, mut tested, mut visible_total) = (0.0, 0.0, 0u64, 0u64);
    let mut visible = Vec::new();
    let mut batcher = Batcher::new();
    let (mut items_total, mut batches_total) = (0u64, 0u64);
    for frame in 0..frames {
        let t = frame as f32 / frames as f32 * std::f32::consts::TAU;
        let eye = Vec3::new(1000.0 + 600.0 * t.cos(), 20.0, 1000.0 + 600.0 * t.sin());
        let target = Vec3::new(1000.0, 0.0, 1000.0);
        let fr = Frustum::from_view_projection(
            &view_proj(eye, target, 1.0, 16.0 / 9.0, 0.5, 400.0),
            DepthRange::ZeroToOne,
        );

        let start = Instant::now();
        let brute = boxes.iter().filter(|b| fr.intersects(b)).count();
        brute_time += start.elapsed().as_secs_f64();

        visible.clear();
        let start = Instant::now();
        let stats = grid.query(&fr, &mut visible);
        grid_time += start.elapsed().as_secs_f64();
        assert_eq!(visible.len(), brute, "grid and brute force must agree");
        tested += u64::from(stats.objects_tested);
        visible_total += visible.len() as u64;

        let items: Vec<DrawItem> = visible
            .iter()
            .map(|&id| DrawItem {
                mesh: id % MESHES,
                material: (id / MESHES) % MATERIALS,
                instance: id,
                depth: (boxes[id as usize].center() - eye).length(),
            })
            .collect();
        let b = batcher.build(&items);
        items_total += u64::from(b.items);
        batches_total += u64::from(b.batches);
    }
    let f = f64::from(frames);
    println!("visible per frame:          {:.0}", visible_total as f64 / f);
    println!("objects tested, brute force: {}", boxes.len());
    println!("objects tested, loose grid:  {:.0}", tested as f64 / f);
    println!("cull time, brute force:      {:.3} ms/frame", brute_time * 1000.0 / f);
    println!("cull time, loose grid:       {:.3} ms/frame", grid_time * 1000.0 / f);
    println!("draw calls before batching:  {:.0}", items_total as f64 / f);
    println!("draw calls after batching:   {:.0}", batches_total as f64 / f);
}
