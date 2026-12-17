use super::{distance_error::DistanceError, world_position::WorldPosition};

/// A distance in the world, measured in metres.
///
/// Finite and never negative; zero is a distance. `-0.0` is stored as `0.0`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct WorldDistance {
    metres: f64,
}

impl WorldDistance {
    /// Create a new world distance from metres.
    ///
    /// # Errors
    /// - [`DistanceError::Negative`] if the distance is below zero.
    /// - [`DistanceError::NotFinite`] if the distance is not finite (NaN or infinity).
    pub fn from_metres(metres: f64) -> Result<Self, DistanceError> {
        if !metres.is_finite() {
            return Err(DistanceError::NotFinite);
        }

        // A value comparison, so -0.0 (equal to 0.0) is accepted, then normalised below.
        if metres < 0.0 {
            return Err(DistanceError::Negative);
        }

        Ok(Self {
            metres: metres.abs(),
        })
    }

    /// The straight-line distance between two positions, through all three axes.
    pub(super) fn between(a: WorldPosition, b: WorldPosition) -> Self {
        let dx = a.x.metres() - b.x.metres();
        let dy = a.y.metres() - b.y.metres();
        let dz = a.z.metres() - b.z.metres();
        let distance = (dx * dx + dy * dy + dz * dz).sqrt();
        // Valid without checking: each difference is at most 2 × the coordinate limit, so
        // the sum of squares is finite, and its square root is finite and non-negative.
        Self { metres: distance }
    }

    /// Return the distance in metres.
    pub fn metres(self) -> f64 {
        self.metres
    }
}
