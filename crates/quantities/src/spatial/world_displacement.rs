use crate::progress::Progress;

use super::{Direction, DisplacementError, WorldDistance};

/// A signed offset in world space: how far to move along each axis, in metres.
///
/// Every part is finite. A displacement has no world limit of its own: only the
/// position it moves does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldDisplacement {
    x: f64,
    y: f64,
    z: f64,
}

impl WorldDisplacement {
    /// No offset at all.
    pub const ZERO: WorldDisplacement = WorldDisplacement {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// Create a displacement of `x`, `y` and `z` metres along each axis.
    ///
    /// # Errors
    /// - [`DisplacementError::NotFinite`] if any part is NaN or infinite.
    pub fn from_metres(x: f64, y: f64, z: f64) -> Result<Self, DisplacementError> {
        if [x, y, z].iter().all(|v| v.is_finite()) {
            Ok(Self { x, y, z })
        } else {
            Err(DisplacementError::NotFinite)
        }
    }

    /// Create a displacement without checking its parts, for callers in this crate that
    /// can show every part is finite (such as the offset between two world positions).
    ///
    /// The caller is responsible for that: a NaN or infinite part here breaks the
    /// type's guarantee. Anything that cannot show it uses [`Self::from_metres`].
    pub(crate) fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Return the offset along the x-axis, in metres.
    pub fn x_metres(self) -> f64 {
        self.x
    }

    /// Return the offset along the y-axis, in metres.
    pub fn y_metres(self) -> f64 {
        self.y
    }

    /// Return the offset along the z-axis, in metres.
    pub fn z_metres(self) -> f64 {
        self.z
    }

    /// Create the displacement that goes `distance` in `direction`.
    ///
    /// Infallible: every direction and distance gives a valid displacement.
    pub fn along(direction: Direction, distance: WorldDistance) -> Self {
        // Each part of a direction is within ±1 and a distance is finite, so each
        // product is finite and needs no check.
        let [x, y, z] = direction.parts().map(|v| v * distance.metres());
        Self { x, y, z }
    }

    /// This displacement, shortened to `by` of its length.
    pub(crate) fn scaled(self, by: Progress) -> Self {
        // Finite parts times something from 0 to 1 stay finite, so no check is needed.
        Self::new(
            self.x * by.value(),
            self.y * by.value(),
            self.z * by.value(),
        )
    }
}
