use super::TerrainError;
use crate::spatial::WorldDistance;

/// The distance between neighbouring samples of the terrain grid, the same along every axis.
///
/// Guaranteed non-zero: the only constructor rejects zero, so code that divides by the
/// spacing (such as turning a coordinate into a grid index) needn't check it again.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct GridSpacing {
    /// The spacing as a world distance; never [`WorldDistance::ZERO`].
    distance: WorldDistance,
}

impl GridSpacing {
    /// Spacing below this bound at edge-of-world (1e9m) would overflow.
    pub const LOWER_BOUND: f64 = 1e-9;

    /// A grid spacing of `distance`.
    ///
    /// # Errors
    /// - [`TerrainError::ZeroSpacing`] if `distance` is zero.
    /// - [`TerrainError::TooFine`] if `distance` is too fine for grid indices to reach
    ///   [`WorldCoordinate::LIMIT_METRES`](crate::spatial::WorldCoordinate::LIMIT_METRES)
    ///   without overflowing `i64`.
    pub fn new(distance: WorldDistance) -> Result<Self, TerrainError> {
        if distance == WorldDistance::ZERO {
            Err(TerrainError::ZeroSpacing)
        } else if distance.metres() < Self::LOWER_BOUND {
            Err(TerrainError::TooFine)
        } else {
            Ok(Self { distance })
        }
    }

    /// The spacing in metres, as a bare `f64` for grid arithmetic; always non-zero.
    /// The spacing as a distance.
    pub fn distance(self) -> WorldDistance {
        self.distance
    }

    pub fn metres(self) -> f64 {
        self.distance.metres()
    }
}

#[cfg(test)]
#[path = "grid_spacing.tests.rs"]
mod tests;
