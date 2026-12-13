//! # Optipus
//!
//! A game engine built to run demanding 3D games on modest PCs.
//!
//! **Status: early (0.x).** Optipus does not render anything yet. What exists today is the
//! performance core that the rest of the engine will be built around:
//!
//! - [`cull`]: draw only what the camera sees, deciding whole groups of objects at once.
//! - [`batch`]: draw what remains in as few draw calls as possible.
//! - [`cache`]: keep reusable resources in memory within a fixed budget.
//!
//! Each module is also published as its own crate (`optipus-cull`, `optipus-batch`,
//! `optipus-cache`), so existing engines can use one piece without the rest.
//!
//! ```
//! use optipus::cull::{Aabb, DepthRange, Frustum, LooseGrid, Vec3};
//! use optipus::batch::{Batcher, DrawItem};
//!
//! // Column-major view-projection matrix, from your camera (identity here for brevity).
//! let view_proj = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
//! let frustum = Frustum::from_view_projection(&view_proj, DepthRange::ZeroToOne);
//!
//! let mut grid = LooseGrid::new(32.0);
//! grid.insert(0, Aabb::from_center_half_extents(Vec3::new(0.0, 0.0, 0.5), Vec3::splat(0.2)));
//! grid.insert(1, Aabb::from_center_half_extents(Vec3::new(9.0, 0.0, 0.5), Vec3::splat(0.2)));
//!
//! let mut visible = Vec::new();
//! grid.query(&frustum, &mut visible);
//! assert_eq!(visible, vec![0]);
//!
//! let items: Vec<DrawItem> = visible
//!     .iter()
//!     .map(|&id| DrawItem { mesh: 0, material: 0, instance: id, depth: 0.5 })
//!     .collect();
//! let mut batcher = Batcher::new();
//! let stats = batcher.build(&items);
//! assert_eq!(stats.batches, 1);
//! ```

#![forbid(unsafe_code)]

pub use optipus_batch as batch;
pub use optipus_cache as cache;
pub use optipus_cull as cull;
