//! End-to-end check of the frame pipeline: cull a scene, batch the result, keep resources in
//! the cache, and verify the stages agree with each other.

use optipus::batch::{Batcher, DrawItem};
use optipus::cache::MemoryCache;
use optipus::cull::{Aabb, DepthRange, Frustum, LooseGrid, Vec3};

const IDENTITY: [f32; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

#[test]
fn cull_then_batch_then_cache() {
    // A 40 x 40 field of small boxes across clip space; with an identity view-projection only
    // the central [-1, 1] square is visible.
    let mut grid = LooseGrid::new(0.3);
    let mut boxes = Vec::new();
    for x in 0..40 {
        for y in 0..40 {
            let c = Vec3::new(-2.0 + x as f32 * 0.1, -2.0 + y as f32 * 0.1, 0.5);
            let b = Aabb::from_center_half_extents(c, Vec3::splat(0.01));
            grid.insert(boxes.len() as u32, b);
            boxes.push(b);
        }
    }
    let frustum = Frustum::from_view_projection(&IDENTITY, DepthRange::ZeroToOne);
    let mut visible = Vec::new();
    let stats = grid.query(&frustum, &mut visible);
    let expected = boxes.iter().filter(|b| frustum.intersects(b)).count();
    assert_eq!(visible.len(), expected);
    assert!(stats.objects_tested < boxes.len() as u32);

    let items: Vec<DrawItem> = visible
        .iter()
        .map(|&id| DrawItem { mesh: id % 4, material: id % 2, instance: id, depth: 0.5 })
        .collect();
    let mut batcher = Batcher::new();
    let b = batcher.build(&items);
    assert_eq!(b.items as usize, visible.len());
    assert!(b.batches <= 8, "4 meshes x 2 materials at most");
    assert_eq!(batcher.instances().len(), visible.len());

    // Cache one "uploaded" resource per batch; a second frame hits the cache every time.
    let mut cache = MemoryCache::new(1 << 20);
    for frame in 0..2 {
        for batch in batcher.batches() {
            let key = (batch.mesh, batch.material);
            if cache.get(&key).is_none() {
                assert_eq!(frame, 0, "second frame must not miss");
                cache.insert(key, vec![0u8; 1024], 1024).unwrap();
            }
        }
    }
    assert_eq!(cache.stats().hits, u64::from(b.batches));
}
