use super::{Speed, VelocityError};
use crate::{
    spatial::WorldDisplacement,
    time::{SimDuration, TICKS_PER_SECOND},
};

/// How fast and which way something moves: a vector in metres per second, every part finite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Velocity {
    x: f64,
    y: f64,
    z: f64,
}

impl Velocity {
    /// Not moving.
    pub const ZERO: Velocity = Velocity {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// Creates a velocity of `x`, `y` and `z` metres per second along each axis.
    ///
    /// # Errors
    /// - [`VelocityError::NotFinite`] if any part is NaN or infinite.
    pub fn from_metres_per_second(x: f64, y: f64, z: f64) -> Result<Velocity, VelocityError> {
        if [x, y, z].iter().all(|v| v.is_finite()) {
            Ok(Self { x, y, z })
        } else {
            Err(VelocityError::NotFinite)
        }
    }

    /// A velocity from parts that may have overflowed: each kept within the finite range, a
    /// NaN taken as zero. For sums and quotients of finite values in this crate.
    pub(crate) fn clamped(x: f64, y: f64, z: f64) -> Velocity {
        let keep = |v: f64| {
            if v.is_nan() {
                0.0
            } else {
                v.clamp(-f64::MAX, f64::MAX)
            }
        };
        Self {
            x: keep(x),
            y: keep(y),
            z: keep(z),
        }
    }

    /// Returns the part along the x-axis, in metres per second.
    pub fn x(self) -> f64 {
        self.x
    }

    /// Returns the part along the y-axis, in metres per second.
    pub fn y(self) -> f64 {
        self.y
    }

    /// Returns the part along the z-axis (up), in metres per second.
    pub fn z(self) -> f64 {
        self.z
    }

    /// How fast, whichever way: the velocity's length.
    pub fn speed(self) -> Speed {
        Speed::from_finite(self.x.hypot(self.y).hypot(self.z).min(f64::MAX))
    }

    /// The part along the ground: `z` taken out.
    #[must_use]
    pub fn horizontal(self) -> Velocity {
        Self { z: 0.0, ..self }
    }

    /// This velocity and `other` together.
    #[must_use]
    pub fn plus(self, other: Velocity) -> Velocity {
        Self::clamped(self.x + other.x, self.y + other.y, self.z + other.z)
    }

    /// How far this velocity moves something over `duration`.
    #[expect(
        clippy::cast_precision_loss,
        reason = "precision is lost only for play far longer than expected"
    )]
    pub fn displacement_in(self, duration: SimDuration) -> WorldDisplacement {
        let seconds = duration.ticks() as f64 / TICKS_PER_SECOND as f64;
        let part = |v: f64| (v * seconds).clamp(-f64::MAX, f64::MAX);
        // Each part is clamped finite above, so the displacement needs no check.
        WorldDisplacement::new(part(self.x), part(self.y), part(self.z))
    }
}
