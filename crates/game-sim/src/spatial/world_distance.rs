use super::{DistanceError, WorldPosition};

/// A distance in the world, measured in metres.
///
/// Finite and never negative; zero is a distance. `-0.0` is stored as `0.0`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct WorldDistance {
    metres: f64,
}

impl WorldDistance {
    /// No distance at all: the distance from any position to itself.
    pub const ZERO: Self = Self { metres: 0.0 };

    /// The largest distance a `WorldDistance` can hold; results too large for it saturate here.
    pub const MAX: Self = Self { metres: f64::MAX };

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

        // Negatives are rejected above, so abs() only turns -0.0 into 0.0.
        Ok(Self {
            metres: metres.abs(),
        })
    }

    /// Create a new world distance between two world positions.
    pub(super) fn between(a: WorldPosition, b: WorldPosition) -> Self {
        let dx = a.x.metres() - b.x.metres();
        let dy = a.y.metres() - b.y.metres();
        let dz = a.z.metres() - b.z.metres();
        let distance = (dx * dx + dy * dy + dz * dz).sqrt();

        // Each difference is at most 2 × limit, so the sum of squares is finite;
        // the square root of a finite, non-negative value is finite and non-negative.
        Self { metres: distance }
    }

    /// Return the distance in metres.
    pub fn metres(self) -> f64 {
        self.metres
    }
}

#[cfg(test)]
#[path = "world_distance.tests.rs"]
mod tests;
