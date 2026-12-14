//! Visibility culling: decide, as cheaply as possible, which objects the camera can see.
//!
//! Three tools, from the finest to the coarsest:
//!
//! - [`Frustum`]: the six planes of the camera's view volume, built from a view-projection
//!   matrix, tested against an [`Aabb`].
//! - Distance culling: [`Frustum::with_max_distance`] drops what is too far to matter.
//! - [`LooseGrid`]: a spatial index that tests whole cells first. A cell entirely outside the
//!   view rejects all its objects with one test; a cell entirely inside accepts them all
//!   without testing any. Only objects in cells crossing the frustum edge are tested one by one.
//!
//! The crate has no dependencies and no `unsafe` code.

#![forbid(unsafe_code)]

mod grid;
mod math;

pub use grid::{CullStats, LooseGrid, ObjectId};
pub use math::{Aabb, Vec3};

/// Result of testing a volume against a frustum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Containment {
    /// Entirely outside: nothing to draw.
    Outside,
    /// Crosses at least one plane: partly visible.
    Intersecting,
    /// Entirely inside every plane: fully visible.
    Inside,
}

/// A plane `normal · p + d = 0`; points with a positive distance are on the visible side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    /// Unit normal pointing into the visible half-space.
    pub normal: Vec3,
    /// Signed offset from the origin.
    pub d: f32,
}

impl Plane {
    fn from_row(x: f32, y: f32, z: f32, w: f32) -> Self {
        let len = (x * x + y * y + z * z).sqrt();
        let inv = if len > 0.0 { 1.0 / len } else { 0.0 };
        Self { normal: Vec3::new(x * inv, y * inv, z * inv), d: w * inv }
    }

    /// Signed distance from `p` to the plane.
    #[inline]
    pub fn distance(&self, p: Vec3) -> f32 {
        self.normal.dot(p) + self.d
    }
}

/// Clip-space depth convention of the projection matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepthRange {
    /// Depth in `[0, 1]`: Direct3D, Vulkan, Metal, wgpu.
    ZeroToOne,
    /// Depth in `[-1, 1]`: OpenGL.
    NegativeOneToOne,
}

/// The camera's view volume: left, right, bottom, top, near and far planes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frustum {
    /// Left, right, bottom, top, near, far.
    pub planes: [Plane; 6],
}

impl Frustum {
    /// Extracts the planes from a **column-major** view-projection matrix (the layout used by
    /// glam, nalgebra, GLSL, HLSL with `column_major` and most engines' math libraries).
    pub fn from_view_projection(m: &[f32; 16], depth: DepthRange) -> Self {
        let row = |i: usize| [m[i], m[4 + i], m[8 + i], m[12 + i]];
        let (r0, r1, r2, r3) = (row(0), row(1), row(2), row(3));
        let add =
            |a: [f32; 4], b: [f32; 4]| Plane::from_row(a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]);
        let sub =
            |a: [f32; 4], b: [f32; 4]| Plane::from_row(a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]);
        let near = match depth {
            DepthRange::ZeroToOne => Plane::from_row(r2[0], r2[1], r2[2], r2[3]),
            DepthRange::NegativeOneToOne => add(r3, r2),
        };
        Self { planes: [add(r3, r0), sub(r3, r0), add(r3, r1), sub(r3, r1), near, sub(r3, r2)] }
    }

    /// Replaces the far plane so that nothing beyond `max_distance` from `eye` along
    /// `forward` is kept. Cheap distance culling that also shortens the far plane.
    pub fn with_max_distance(mut self, eye: Vec3, forward: Vec3, max_distance: f32) -> Self {
        let n = forward.normalized().scale(-1.0);
        let far_point = eye + forward.normalized().scale(max_distance);
        self.planes[5] = Plane { normal: n, d: -n.dot(far_point) };
        self
    }

    /// Classifies an axis-aligned box against the frustum. Conservative: a box reported as
    /// visible may, near the frustum's corners, be just outside; a box reported as
    /// [`Containment::Outside`] is always invisible.
    pub fn classify(&self, b: &Aabb) -> Containment {
        let mut inside = true;
        for p in &self.planes {
            // The box corner furthest along the normal (positive vertex) and the nearest one.
            let pos = Vec3::new(
                if p.normal.x >= 0.0 { b.max.x } else { b.min.x },
                if p.normal.y >= 0.0 { b.max.y } else { b.min.y },
                if p.normal.z >= 0.0 { b.max.z } else { b.min.z },
            );
            if p.distance(pos) < 0.0 {
                return Containment::Outside;
            }
            let neg = Vec3::new(
                if p.normal.x >= 0.0 { b.min.x } else { b.max.x },
                if p.normal.y >= 0.0 { b.min.y } else { b.max.y },
                if p.normal.z >= 0.0 { b.min.z } else { b.max.z },
            );
            if p.distance(neg) < 0.0 {
                inside = false;
            }
        }
        if inside {
            Containment::Inside
        } else {
            Containment::Intersecting
        }
    }

    /// Classifies a bounding sphere against the six normalized frustum planes.
    /// `center` must be finite and `radius` must be finite and nonnegative.
    /// A sphere touching a plane from outside is [`Containment::Intersecting`]; one
    /// touching only from inside is [`Containment::Inside`]. Like [`Self::classify`],
    /// this is conservative near frustum corners: it may keep an invisible sphere.
    pub fn classify_sphere(&self, center: Vec3, radius: f32) -> Containment {
        let mut inside = true;
        for plane in &self.planes {
            let distance = plane.distance(center);
            if distance < -radius {
                return Containment::Outside;
            }
            if distance < radius {
                inside = false;
            }
        }
        if inside {
            Containment::Inside
        } else {
            Containment::Intersecting
        }
    }

    /// True unless the box is entirely outside.
    #[inline]
    pub fn intersects(&self, b: &Aabb) -> bool {
        self.classify(b) != Containment::Outside
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Column-major perspective (right-handed, looking down -Z, depth 0..1) times identity view.
    pub(crate) fn camera(fov_y: f32, aspect: f32, near: f32, far: f32) -> [f32; 16] {
        let f = 1.0 / (fov_y * 0.5).tan();
        let a = far / (near - far);
        [
            f / aspect,
            0.0,
            0.0,
            0.0, //
            0.0,
            f,
            0.0,
            0.0, //
            0.0,
            0.0,
            a,
            -1.0, //
            0.0,
            0.0,
            a * near,
            0.0,
        ]
    }

    fn cube(center: Vec3, half: f32) -> Aabb {
        Aabb::from_center_half_extents(center, Vec3::splat(half))
    }

    #[test]
    fn classifies_boxes_around_a_camera() {
        let fr = Frustum::from_view_projection(&camera(1.2, 16.0 / 9.0, 0.1, 100.0), DepthRange::ZeroToOne);
        assert_eq!(fr.classify(&cube(Vec3::new(0.0, 0.0, -10.0), 1.0)), Containment::Inside);
        assert_eq!(fr.classify(&cube(Vec3::new(0.0, 0.0, 10.0), 1.0)), Containment::Outside, "behind");
        assert_eq!(fr.classify(&cube(Vec3::new(0.0, 0.0, -150.0), 1.0)), Containment::Outside, "past far");
        assert_eq!(fr.classify(&cube(Vec3::new(500.0, 0.0, -10.0), 1.0)), Containment::Outside, "far right");
        assert_eq!(fr.classify(&cube(Vec3::new(0.0, 0.0, -100.0), 1.0)), Containment::Intersecting, "on far");
        assert_eq!(fr.classify(&cube(Vec3::new(0.0, 0.0, 0.0), 1.0)), Containment::Intersecting, "on near");
    }

    #[test]
    fn classifies_spheres_around_a_camera() {
        let fr = Frustum::from_view_projection(&camera(1.2, 16.0 / 9.0, 0.1, 100.0), DepthRange::ZeroToOne);
        assert_eq!(fr.classify_sphere(Vec3::new(0.0, 0.0, -10.0), 1.0), Containment::Inside);
        assert_eq!(fr.classify_sphere(Vec3::new(0.0, 0.0, 10.0), 1.0), Containment::Outside);
        assert_eq!(fr.classify_sphere(Vec3::new(0.0, 0.0, -150.0), 1.0), Containment::Outside);
        assert_eq!(fr.classify_sphere(Vec3::new(500.0, 0.0, -10.0), 1.0), Containment::Outside);
        assert_eq!(fr.classify_sphere(Vec3::new(0.0, 0.0, -100.0), 1.0), Containment::Intersecting);
        assert_eq!(fr.classify_sphere(Vec3::new(0.0, 0.0, -0.1), 0.05), Containment::Intersecting);
    }

    #[test]
    fn sphere_boundaries_on_every_plane() {
        let normals = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, -1.0),
        ];
        let fr = Frustum { planes: normals.map(|normal| Plane { normal, d: 1.0 }) };
        assert_eq!(fr.classify_sphere(Vec3::ZERO, 0.0), Containment::Inside);
        assert_eq!(fr.classify_sphere(Vec3::ZERO, 1.0), Containment::Inside);
        for normal in normals {
            assert_eq!(fr.classify_sphere(normal.scale(2.0), 0.25), Containment::Outside);
            assert_eq!(fr.classify_sphere(normal.scale(0.8), 0.3), Containment::Intersecting);
            assert_eq!(fr.classify_sphere(normal.scale(0.5), 0.5), Containment::Inside, "internal tangent");
            assert_eq!(
                fr.classify_sphere(normal.scale(1.5), 0.5),
                Containment::Intersecting,
                "external tangent"
            );
            assert_eq!(fr.classify_sphere(normal.scale(1.5001), 0.5), Containment::Outside);
            assert_eq!(fr.classify_sphere(normal, 0.0), Containment::Inside, "point on boundary");
        }
    }

    #[test]
    fn spheres_respect_depth_conventions_and_max_distance() {
        let mut m = camera(1.2, 1.0, 0.1, 100.0);
        for c in 0..4 {
            m[c * 4 + 2] = 2.0 * m[c * 4 + 2] - m[c * 4 + 3];
        }
        let fr = Frustum::from_view_projection(&m, DepthRange::NegativeOneToOne);
        assert_eq!(fr.classify_sphere(Vec3::new(0.0, 0.0, -10.0), 1.0), Containment::Inside);
        assert_eq!(fr.classify_sphere(Vec3::new(0.0, 0.0, -0.1), 0.05), Containment::Intersecting);
        let limited = fr.with_max_distance(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), 50.0);
        assert_eq!(limited.classify_sphere(Vec3::new(0.0, 0.0, -40.0), 1.0), Containment::Inside);
        assert_eq!(limited.classify_sphere(Vec3::new(0.0, 0.0, -50.0), 1.0), Containment::Intersecting);
        assert_eq!(limited.classify_sphere(Vec3::new(0.0, 0.0, -60.0), 1.0), Containment::Outside);
    }

    #[test]
    fn opengl_depth_convention() {
        // Same perspective remapped to -1..1 depth: z' = 2z - w.
        let mut m = camera(1.2, 1.0, 0.1, 100.0);
        for c in 0..4 {
            m[c * 4 + 2] = 2.0 * m[c * 4 + 2] - m[c * 4 + 3];
        }
        let fr = Frustum::from_view_projection(&m, DepthRange::NegativeOneToOne);
        assert_eq!(fr.classify(&cube(Vec3::new(0.0, 0.0, -10.0), 1.0)), Containment::Inside);
        assert_eq!(fr.classify(&cube(Vec3::new(0.0, 0.0, 5.0), 1.0)), Containment::Outside);
        assert_eq!(fr.classify(&cube(Vec3::new(0.0, 0.0, -150.0), 1.0)), Containment::Outside);
    }

    #[test]
    fn max_distance_drops_far_objects() {
        let fr = Frustum::from_view_projection(&camera(1.2, 1.0, 0.1, 1000.0), DepthRange::ZeroToOne)
            .with_max_distance(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), 50.0);
        assert!(fr.intersects(&cube(Vec3::new(0.0, 0.0, -40.0), 1.0)));
        assert!(!fr.intersects(&cube(Vec3::new(0.0, 0.0, -60.0), 1.0)));
    }
}
