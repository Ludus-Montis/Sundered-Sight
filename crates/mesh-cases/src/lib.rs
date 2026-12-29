//! Benchmark terrain for the mesher (spec 0006, 3a.6 settled point 5): sampled volumes of
//! known shapes, sampled as the world samples them, and the checks a mesh of them must pass.
//! Every mesher on trial reads the same cases, so none shapes its own benchmark.

mod case;
mod checks;
mod colours;
mod room;
mod sampling;
mod shapes;
mod triangle;

pub use case::Case;
pub use checks::{
    doubled_triangles, farthest_from_surface, nearest_corner, open_edges, wrong_colours,
};
pub use colours::{EARTH, STONE};
pub use triangle::Triangle;
