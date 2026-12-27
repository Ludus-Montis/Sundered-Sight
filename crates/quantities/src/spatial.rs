//! Continuous world space: coordinates, distances, positions and bounds.
mod bounds_error;
mod coordinate_error;
mod direction;
mod direction_error;
mod displacement_error;
mod distance_error;
mod surface_distance;
mod world_bounds;
mod world_coordinate;
mod world_displacement;
mod world_distance;
mod world_position;

pub use bounds_error::BoundsError;
pub use coordinate_error::CoordinateError;
pub use direction::Direction;
pub use direction_error::DirectionError;
pub use displacement_error::DisplacementError;
pub use distance_error::DistanceError;
pub use surface_distance::SurfaceDistance;
pub use world_bounds::WorldBounds;
pub use world_coordinate::WorldCoordinate;
pub use world_displacement::WorldDisplacement;
pub use world_distance::WorldDistance;
pub use world_position::WorldPosition;
