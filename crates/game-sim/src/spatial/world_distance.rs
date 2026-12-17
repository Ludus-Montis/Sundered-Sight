use super::{DistanceError, WorldPosition};

/// A distance in the world, measured in metres.
///
/// Values are finite and non-negative. Zero is a valid distance.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct WorldDistance {
    metres: f64,
}

impl WorldDistance {
    /// Create a new world distance from metres.
    ///
    /// # Errors
    /// - [`DistanceError::Negative`] if the distance is below zero, -0.0 is valid.
    /// - [`DistanceError::NotFinite`] if the distance is not finite (NaN or infinity).
    pub fn from_metres(metres: f64) -> Result<Self, DistanceError> {
        if !metres.is_finite() {
            return Err(DistanceError::NotFinite);
        }

        // World distances are never negative, but zero is a valid distance.
        // This allows for -0.0 to be normalised to 0.0, which is a valid distance.
        if metres < 0.0 {
            return Err(DistanceError::Negative);
        }

        // Each distance must be non-negative, taking the absolute value ensures that.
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
        // the square root of a finite, non-negative value is finite and non-negative
        Self { metres: distance }
    }

    /// Return the distance in metres.
    pub fn metres(self) -> f64 {
        self.metres
    }
}
