use std::collections::HashMap;

use crate::{Aabb, Containment, Frustum, Vec3};

/// Identifier chosen by the caller for an object in a [`LooseGrid`] (an entity index, a
/// handle…). Must be unique within one grid.
pub type ObjectId = u32;

/// What one [`LooseGrid::query`] did, to measure how much work culling saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CullStats {
    /// Non-empty cells tested against the frustum.
    pub cells_tested: u32,
    /// Cells entirely outside: all their objects rejected by one test.
    pub cells_rejected: u32,
    /// Cells entirely inside: all their objects accepted without any test.
    pub cells_accepted: u32,
    /// Objects tested one by one (those in cells crossing the frustum's edge).
    pub objects_tested: u32,
    /// Objects returned as visible.
    pub visible: u32,
}

#[derive(Default)]
struct Cell {
    objects: Vec<ObjectId>,
    /// Union of the members' boxes; may extend beyond the cell ("loose").
    bounds: Option<Aabb>,
    dirty: bool,
}

/// Loose uniform grid. Each object lives in the single cell containing its centre, and each
/// cell keeps the exact union of its members' boxes, so large objects never need to be
/// stored twice and queries never return duplicates.
///
/// Updates are O(1) amortised: moving an object only touches its old and new cells, and a
/// cell's bounds are recomputed lazily, at the next query, only if an object left it.
pub struct LooseGrid {
    cell_size: f32,
    inv_cell: f32,
    cells: HashMap<(i32, i32, i32), Cell>,
    objects: HashMap<ObjectId, (Aabb, (i32, i32, i32))>,
}

impl LooseGrid {
    /// Creates an empty grid. A good `cell_size` is a few times the size of a typical object
    /// (for example 16 to 64 metres for a city of buildings).
    ///
    /// # Panics
    /// If `cell_size` is not a positive finite number.
    pub fn new(cell_size: f32) -> Self {
        assert!(cell_size.is_finite() && cell_size > 0.0, "cell_size must be positive");
        Self { cell_size, inv_cell: 1.0 / cell_size, cells: HashMap::new(), objects: HashMap::new() }
    }

    /// Cell size given at creation.
    pub fn cell_size(&self) -> f32 {
        self.cell_size
    }

    /// Number of objects in the grid.
    pub fn len(&self) -> usize {
        self.objects.len()
    }

    /// True when the grid holds no object.
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }

    fn key(&self, p: Vec3) -> (i32, i32, i32) {
        let k = |v: f32| (v * self.inv_cell).floor() as i32;
        (k(p.x), k(p.y), k(p.z))
    }

    /// Inserts an object, or moves it if `id` is already present.
    pub fn insert(&mut self, id: ObjectId, bounds: Aabb) {
        let key = self.key(bounds.center());
        if let Some((_, old_key)) = self.objects.get(&id).copied() {
            if old_key == key {
                self.objects.insert(id, (bounds, key));
                let cell = self.cells.get_mut(&key).expect("cell of a stored object");
                // Growing is exact; shrinking is handled by a lazy recompute.
                cell.bounds = Some(cell.bounds.map_or(bounds, |b| b.union(&bounds)));
                cell.dirty = true;
                return;
            }
            self.detach(id, old_key);
        }
        self.objects.insert(id, (bounds, key));
        let cell = self.cells.entry(key).or_default();
        cell.objects.push(id);
        cell.bounds = Some(cell.bounds.map_or(bounds, |b| b.union(&bounds)));
    }

    /// Removes an object. Returns false if it was not in the grid.
    pub fn remove(&mut self, id: ObjectId) -> bool {
        match self.objects.remove(&id) {
            Some((_, key)) => {
                self.detach(id, key);
                true
            }
            None => false,
        }
    }

    fn detach(&mut self, id: ObjectId, key: (i32, i32, i32)) {
        if let Some(cell) = self.cells.get_mut(&key) {
            if let Some(i) = cell.objects.iter().position(|&o| o == id) {
                cell.objects.swap_remove(i);
            }
            if cell.objects.is_empty() {
                self.cells.remove(&key);
            } else {
                cell.dirty = true;
            }
        }
    }

    fn refresh(&mut self) {
        for cell in self.cells.values_mut().filter(|c| c.dirty) {
            let mut b = Aabb::EMPTY;
            for id in &cell.objects {
                b = b.union(&self.objects[id].0);
            }
            cell.bounds = Some(b);
            cell.dirty = false;
        }
    }

    /// Appends to `out` the ids of every object not entirely outside `frustum`, in no
    /// particular order, and returns what the query cost. `out` is not cleared, so one
    /// buffer can be reused frame after frame without allocating.
    pub fn query(&mut self, frustum: &Frustum, out: &mut Vec<ObjectId>) -> CullStats {
        self.refresh();
        let mut s = CullStats::default();
        let start = out.len();
        for cell in self.cells.values() {
            let Some(bounds) = cell.bounds else { continue };
            s.cells_tested += 1;
            match frustum.classify(&bounds) {
                Containment::Outside => s.cells_rejected += 1,
                Containment::Inside => {
                    s.cells_accepted += 1;
                    out.extend_from_slice(&cell.objects);
                }
                Containment::Intersecting => {
                    for id in &cell.objects {
                        s.objects_tested += 1;
                        if frustum.intersects(&self.objects[id].0) {
                            out.push(*id);
                        }
                    }
                }
            }
        }
        s.visible = (out.len() - start) as u32;
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::camera;
    use crate::DepthRange;

    fn frustum() -> Frustum {
        Frustum::from_view_projection(&camera(1.2, 1.0, 0.1, 200.0), DepthRange::ZeroToOne)
    }

    fn unit(x: f32, z: f32) -> Aabb {
        Aabb::from_center_half_extents(Vec3::new(x, 0.0, z), Vec3::splat(0.5))
    }

    /// The grid must return exactly what testing every object would.
    #[test]
    fn matches_brute_force() {
        let fr = frustum();
        let mut g = LooseGrid::new(8.0);
        let mut all = Vec::new();
        let mut id = 0;
        for x in -60..60 {
            for z in -60..60 {
                let b = unit(x as f32 * 3.0, z as f32 * 3.0);
                g.insert(id, b);
                all.push((id, b));
                id += 1;
            }
        }
        let mut got = Vec::new();
        let stats = g.query(&fr, &mut got);
        got.sort_unstable();
        let mut want: Vec<_> = all.iter().filter(|(_, b)| fr.intersects(b)).map(|(i, _)| *i).collect();
        want.sort_unstable();
        assert_eq!(got, want);
        assert!(stats.cells_rejected > 0 && stats.cells_accepted > 0);
        assert!((stats.objects_tested as usize) < all.len() / 4, "most objects decided per cell: {stats:?}");
    }

    #[test]
    fn moves_and_removals_keep_results_exact() {
        let fr = frustum();
        let mut g = LooseGrid::new(4.0);
        g.insert(1, unit(0.0, -10.0));
        g.insert(2, unit(0.0, 50.0)); // behind the camera
                                      // A huge object centred behind the camera but reaching into view.
        g.insert(3, Aabb::new(Vec3::new(-2.0, -1.0, -30.0), Vec3::new(2.0, 1.0, 60.0)));
        let mut out = Vec::new();
        g.query(&fr, &mut out);
        out.sort_unstable();
        assert_eq!(out, vec![1, 3]);

        g.insert(2, unit(0.0, -20.0)); // moved into view
        g.insert(1, unit(0.0, 20.0)); // moved out of view
        assert!(g.remove(3));
        assert!(!g.remove(3));
        out.clear();
        g.query(&fr, &mut out);
        assert_eq!(out, vec![2]);
        assert_eq!(g.len(), 2);
    }

    #[test]
    fn shrinking_inside_a_cell_is_recomputed() {
        let fr = frustum();
        let mut g = LooseGrid::new(1000.0);
        g.insert(1, unit(0.0, 30.0)); // behind
        g.insert(2, Aabb::new(Vec3::new(-1.0, -1.0, -10.0), Vec3::new(1.0, 1.0, 40.0)));
        g.insert(2, unit(0.0, 20.0)); // shrinks to behind the camera, same cell
        let mut out = Vec::new();
        g.query(&fr, &mut out);
        assert!(out.is_empty(), "stale cell bounds must not leak objects: {out:?}");
    }

    #[test]
    #[should_panic]
    fn rejects_zero_cell_size() {
        let _ = LooseGrid::new(0.0);
    }
}
