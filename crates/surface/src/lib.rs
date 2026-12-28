//! The terrain mesher (spec 0006, 3a.6 spike C): a region's sampled volume as a plain,
//! engine-free surface of quads, by uniform Dual Contouring (Decision 0117-1).
//!
//! A [`Surface`] is laid out as a drawing frontend wants it: four points a quad, each with
//! the quad's own normal, one look a quad, and two triangles a quad by [`Surface::indices`],
//! so a frontend copies it into its mesh with a map, not a rebuild.

mod cells;
mod field;
mod fit;
mod point;
mod quads;
mod surface;
mod vector;

pub use point::{SurfaceNormal, SurfacePoint};
pub use surface::{Surface, SurfaceParts};
