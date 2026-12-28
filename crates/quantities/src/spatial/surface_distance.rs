use super::{DistanceError, WorldDistance};
use crate::numeric::positive_zero;
use crate::progress::Progress;

/// How far a point is from the nearest surface, in metres, and on which side: negative inside
/// solid, positive in open air (Decision 0005). A point exactly on a surface is solid.
///
/// Finite. `-0.0` is stored as `0.0`. Unlike a [`WorldDistance`], which is a length and never
/// negative, its sign is its meaning: where it changes, there is a surface.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct SurfaceDistance {
    metres: f64,
}

impl SurfaceDistance {
    /// A surface distance of `metres`: negative inside solid, positive in open air.
    ///
    /// # Errors
    /// - [`DistanceError::NotFinite`] if `metres` is NaN or infinite. It is never
    ///   [`DistanceError::Negative`]: a surface distance may be negative.
    pub fn from_metres(metres: f64) -> Result<Self, DistanceError> {
        if metres.is_finite() {
            Ok(Self::finite(metres))
        } else {
            Err(DistanceError::NotFinite)
        }
    }

    /// `distance` into open air from the nearest surface. Can't fail: a [`WorldDistance`] is
    /// finite. Zero away is on the surface, so solid.
    pub fn outside(distance: WorldDistance) -> Self {
        Self::finite(distance.metres())
    }

    /// The surface distance in metres: negative inside solid, positive in open air.
    pub fn metres(self) -> f64 {
        self.metres
    }

    /// Whether the point is solid: on the surface or inside it, zero or below (Decision 0005).
    pub fn is_solid(self) -> bool {
        self.metres <= 0.0
    }

    /// The smaller of the two: the distance to the union of two solids.
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        if other.metres < self.metres {
            other
        } else {
            self
        }
    }

    /// `by` of the way from `self` to `other`: `self` at [`Progress::NONE`], `other` at
    /// [`Progress::COMPLETE`].
    ///
    /// Can't fail. Each end's share is no larger than that end, so the sum can't overflow
    /// except by rounding at the very largest values, and the result is held between the
    /// two ends, which are finite.
    #[must_use]
    pub fn toward(self, other: Self, by: Progress) -> Self {
        let t = by.value();
        let blended = self.metres * (1.0 - t) + other.metres * t;
        let (low, high) = if self.metres <= other.metres {
            (self.metres, other.metres)
        } else {
            (other.metres, self.metres)
        };
        Self::finite(blended.max(low).min(high))
    }

    /// A surface distance of `metres`, which the caller has made sure is finite.
    pub(super) fn finite(metres: f64) -> Self {
        Self {
            metres: positive_zero(metres),
        }
    }
}

#[cfg(test)]
#[path = "surface_distance.tests.rs"]
mod tests;
