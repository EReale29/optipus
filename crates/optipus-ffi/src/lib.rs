//! C ABI for Optipus. The header is `include/optipus.h`; the C++ and C# examples in
//! `examples/` call these functions.
//!
//! Rules for callers: pass only handles returned by [`optipus_grid_new`], never use a handle
//! after [`optipus_grid_free`], and give buffers at least as long as the lengths passed.
//! A Rust panic never crosses the boundary: the release profile aborts instead.

use optipus_cull::{Aabb, DepthRange, Frustum, LooseGrid, ObjectId, Vec3};

/// Opaque handle to a culling grid.
pub struct OptipusGrid {
    grid: LooseGrid,
    /// Reused between queries so a frame does not allocate.
    scratch: Vec<ObjectId>,
}

/// Counters returned by [`optipus_grid_query`]. Mirrors `optipus_cull::CullStats`.
#[repr(C)]
#[derive(Debug, Default)]
pub struct OptipusCullStats {
    /// Non-empty cells tested.
    pub cells_tested: u32,
    /// Cells rejected with one test.
    pub cells_rejected: u32,
    /// Cells accepted without testing their objects.
    pub cells_accepted: u32,
    /// Objects tested one by one.
    pub objects_tested: u32,
    /// Visible objects found (may exceed the output capacity).
    pub visible: u32,
}

/// Creates a grid. Returns null if `cell_size` is not a positive finite number.
#[no_mangle]
pub extern "C" fn optipus_grid_new(cell_size: f32) -> *mut OptipusGrid {
    if !(cell_size.is_finite() && cell_size > 0.0) {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::new(OptipusGrid { grid: LooseGrid::new(cell_size), scratch: Vec::new() }))
}

/// Destroys a grid. Null is ignored.
///
/// # Safety
/// `grid` must be null or a handle from [`optipus_grid_new`] not yet freed.
#[no_mangle]
pub unsafe extern "C" fn optipus_grid_free(grid: *mut OptipusGrid) {
    if !grid.is_null() {
        // SAFETY: the caller guarantees the handle came from Box::into_raw and is live.
        drop(unsafe { Box::from_raw(grid) });
    }
}

/// Inserts or moves an object. `min` and `max` point to 3 floats each.
/// Returns false on a null argument.
///
/// # Safety
/// `grid` must be null or a live handle; `min` and `max` must be null or each point to 3
/// readable floats.
#[no_mangle]
pub unsafe extern "C" fn optipus_grid_insert(
    grid: *mut OptipusGrid,
    id: u32,
    min: *const f32,
    max: *const f32,
) -> bool {
    if grid.is_null() || min.is_null() || max.is_null() {
        return false;
    }
    // SAFETY: non-null; the caller guarantees a live handle and 3 floats per pointer.
    let (g, a, b) =
        unsafe { (&mut *grid, std::slice::from_raw_parts(min, 3), std::slice::from_raw_parts(max, 3)) };
    g.grid.insert(id, Aabb::new(Vec3::new(a[0], a[1], a[2]), Vec3::new(b[0], b[1], b[2])));
    true
}

/// Removes an object. Returns false if absent or on a null handle.
///
/// # Safety
/// `grid` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn optipus_grid_remove(grid: *mut OptipusGrid, id: u32) -> bool {
    // SAFETY: the caller guarantees the handle is null or live.
    match unsafe { grid.as_mut() } {
        Some(g) => g.grid.remove(id),
        None => false,
    }
}

/// Writes up to `capacity` visible ids into `out` and returns how many were written.
/// `view_proj` points to 16 floats, column-major. `depth_zero_to_one` selects the Direct3D /
/// Vulkan depth range (true) or OpenGL's (false). `stats` may be null. When
/// `stats->visible` is larger than the return value, `out` was too small.
///
/// # Safety
/// `grid` must be a live handle, `view_proj` must point to 16 readable floats, `out` to
/// `capacity` writable `u32`s (or be null with `capacity == 0`), `stats` to a writable struct
/// or be null.
#[no_mangle]
pub unsafe extern "C" fn optipus_grid_query(
    grid: *mut OptipusGrid,
    view_proj: *const f32,
    depth_zero_to_one: bool,
    out: *mut u32,
    capacity: usize,
    stats: *mut OptipusCullStats,
) -> usize {
    if grid.is_null() || view_proj.is_null() || (out.is_null() && capacity > 0) {
        return 0;
    }
    // SAFETY: non-null; the caller guarantees a live handle and 16 floats.
    let (g, m) = unsafe { (&mut *grid, &*(view_proj as *const [f32; 16])) };
    let depth = if depth_zero_to_one { DepthRange::ZeroToOne } else { DepthRange::NegativeOneToOne };
    g.scratch.clear();
    let s = g.grid.query(&Frustum::from_view_projection(m, depth), &mut g.scratch);
    let n = g.scratch.len().min(capacity);
    if n > 0 {
        // SAFETY: `out` holds at least `capacity >= n` elements and cannot alias `scratch`.
        unsafe { std::ptr::copy_nonoverlapping(g.scratch.as_ptr(), out, n) };
    }
    // SAFETY: null or writable, per the contract.
    if let Some(st) = unsafe { stats.as_mut() } {
        *st = OptipusCullStats {
            cells_tested: s.cells_tested,
            cells_rejected: s.cells_rejected,
            cells_accepted: s.cells_accepted,
            objects_tested: s.objects_tested,
            visible: s.visible,
        };
    }
    n
}

/// Library version as a static NUL-terminated string, e.g. `"0.1.0"`.
#[no_mangle]
pub extern "C" fn optipus_version() -> *const std::ffi::c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDENTITY: [f32; 16] =
        [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

    #[test]
    fn round_trip_through_the_c_abi() {
        assert!(optipus_grid_new(0.0).is_null());
        assert!(optipus_grid_new(f32::NAN).is_null());
        let g = optipus_grid_new(4.0);
        unsafe {
            assert!(optipus_grid_insert(g, 7, [-0.1, -0.1, 0.4].as_ptr(), [0.1, 0.1, 0.6].as_ptr()));
            assert!(optipus_grid_insert(g, 8, [5.0, 5.0, 0.4].as_ptr(), [6.0, 6.0, 0.6].as_ptr()));
            assert!(!optipus_grid_insert(g, 9, std::ptr::null(), [0.0; 3].as_ptr()));
            let mut out = [0u32; 4];
            let mut st = OptipusCullStats::default();
            let n = optipus_grid_query(g, IDENTITY.as_ptr(), true, out.as_mut_ptr(), 4, &mut st);
            assert_eq!((n, out[0], st.visible), (1, 7, 1));
            let none = optipus_grid_query(g, IDENTITY.as_ptr(), true, std::ptr::null_mut(), 0, &mut st);
            assert_eq!((none, st.visible), (0, 1), "stats give the true count even with no room");
            assert!(optipus_grid_remove(g, 7));
            assert!(!optipus_grid_remove(std::ptr::null_mut(), 7));
            optipus_grid_free(g);
            optipus_grid_free(std::ptr::null_mut());
        }
        // SAFETY: optipus_version returns a static NUL-terminated string.
        let v = unsafe { std::ffi::CStr::from_ptr(optipus_version()) };
        assert_eq!(v.to_str().unwrap(), env!("CARGO_PKG_VERSION"));
    }
}
