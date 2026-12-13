//! Draw-call batching: turn a list of visible objects into as few draw calls as possible.
//!
//! On low-end PCs the CPU often limits the frame before the GPU does, and every draw call
//! costs CPU time in the driver. Objects sharing a mesh and a material can be drawn in one
//! instanced call. [`Batcher`] sorts the visible objects by material, then mesh (so state
//! changes are rare too), groups identical pairs into [`Batch`]es, and orders the instances
//! of each batch front to back, which helps the GPU reject hidden pixels early.
//!
//! No dependencies, no `unsafe`, no allocation once the internal buffers have grown.

#![forbid(unsafe_code)]

/// One visible object to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawItem {
    /// Mesh handle (index into your mesh table).
    pub mesh: u32,
    /// Material handle (index into your material table).
    pub material: u32,
    /// Your per-object data index (transform, colour…), copied to the instance list.
    pub instance: u32,
    /// Distance or view depth, used to order instances front to back.
    pub depth: f32,
}

/// One instanced draw call: `count` instances, listed in
/// `Batcher::instances()[first..first + count]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    /// Mesh shared by every instance.
    pub mesh: u32,
    /// Material shared by every instance.
    pub material: u32,
    /// Index of the first instance in [`Batcher::instances`].
    pub first: u32,
    /// Number of instances.
    pub count: u32,
}

/// Before/after numbers for one [`Batcher::build`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BatchStats {
    /// Draw calls without batching (one per object).
    pub items: u32,
    /// Draw calls after batching.
    pub batches: u32,
    /// Material changes between consecutive batches.
    pub material_switches: u32,
}

/// Reusable batch builder. Keep one per render pass and call [`Batcher::build`] every frame.
#[derive(Default)]
pub struct Batcher {
    scratch: Vec<DrawItem>,
    batches: Vec<Batch>,
    instances: Vec<u32>,
    /// Batches with fewer instances than this are still emitted, but [`Batcher::build`]
    /// reports them through [`Batcher::small_batches`] so callers can draw them non-instanced.
    pub min_instances: u32,
}

impl Batcher {
    /// Creates an empty batcher.
    pub fn new() -> Self {
        Self::default()
    }

    /// Groups `items` into batches. Previous results are replaced.
    pub fn build(&mut self, items: &[DrawItem]) -> BatchStats {
        self.scratch.clear();
        self.scratch.extend_from_slice(items);
        self.scratch.sort_unstable_by(|a, b| {
            (a.material, a.mesh).cmp(&(b.material, b.mesh)).then(a.depth.total_cmp(&b.depth))
        });
        self.batches.clear();
        self.instances.clear();
        let mut stats = BatchStats { items: items.len() as u32, ..Default::default() };
        for it in &self.scratch {
            match self.batches.last_mut() {
                Some(b) if b.mesh == it.mesh && b.material == it.material => b.count += 1,
                last => {
                    if last.is_some_and(|b| b.material != it.material) {
                        stats.material_switches += 1;
                    }
                    let first = self.instances.len() as u32;
                    self.batches.push(Batch { mesh: it.mesh, material: it.material, first, count: 1 });
                }
            }
            self.instances.push(it.instance);
        }
        stats.batches = self.batches.len() as u32;
        stats
    }

    /// Batches from the last [`Batcher::build`], ordered by material then mesh.
    pub fn batches(&self) -> &[Batch] {
        &self.batches
    }

    /// Instance indices referenced by the batches, front to back within each batch.
    pub fn instances(&self) -> &[u32] {
        &self.instances
    }

    /// Batches with fewer than [`Batcher::min_instances`] instances.
    pub fn small_batches(&self) -> impl Iterator<Item = &Batch> {
        self.batches.iter().filter(move |b| b.count < self.min_instances)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(mesh: u32, material: u32, instance: u32, depth: f32) -> DrawItem {
        DrawItem { mesh, material, instance, depth }
    }

    #[test]
    fn groups_by_mesh_and_material() {
        let items = [
            item(1, 7, 10, 5.0),
            item(2, 7, 11, 1.0),
            item(1, 7, 12, 2.0),
            item(1, 3, 13, 9.0),
            item(1, 7, 14, 0.5),
        ];
        let mut b = Batcher::new();
        let s = b.build(&items);
        assert_eq!(s, BatchStats { items: 5, batches: 3, material_switches: 1 });
        assert_eq!(
            b.batches(),
            &[
                Batch { mesh: 1, material: 3, first: 0, count: 1 },
                Batch { mesh: 1, material: 7, first: 1, count: 3 },
                Batch { mesh: 2, material: 7, first: 4, count: 1 },
            ]
        );
        assert_eq!(&b.instances()[1..4], &[14, 12, 10], "front to back inside a batch");
    }

    #[test]
    fn every_instance_appears_once() {
        let items: Vec<_> = (0..1000).map(|i| item(i % 7, i % 3, i, (i * 37 % 101) as f32)).collect();
        let mut b = Batcher::new();
        let s = b.build(&items);
        assert_eq!(s.batches, 21);
        let total: u32 = b.batches().iter().map(|x| x.count).sum();
        assert_eq!(total, 1000);
        let mut seen = b.instances().to_vec();
        seen.sort_unstable();
        assert_eq!(seen, (0..1000).collect::<Vec<_>>());
    }

    #[test]
    fn empty_input_and_reuse() {
        let mut b = Batcher { min_instances: 2, ..Batcher::new() };
        assert_eq!(b.build(&[]).batches, 0);
        b.build(&[item(1, 1, 0, 0.0), item(2, 1, 1, 0.0), item(2, 1, 2, 0.0)]);
        assert_eq!(b.small_batches().count(), 1);
        b.build(&[item(5, 5, 0, 0.0)]);
        assert_eq!(b.batches().len(), 1, "previous frame cleared");
    }
}
