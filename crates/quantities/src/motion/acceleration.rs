use super::{AccelerationError, Velocity};
use crate::{
    numeric::finite,
    time::{SimDuration, TICKS_PER_SECOND},
};

/// How fast a velocity changes: a vector in metres per second per second, every part finite
/// (spec 0184, 4.2: what a body leans by).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Acceleration {
    x: f64,
    y: f64,
    z: f64,
}

impl Acceleration {
    /// No change of velocity.
    pub const ZERO: Acceleration = Acceleration {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// The change from `from` to `to` over `over`, held finite.
    ///
    /// # Errors
    /// - [`AccelerationError::NoTime`] if `over` is no time at all.
    #[expect(
        clippy::cast_precision_loss,
        reason = "precision is lost only for durations far longer than a change of velocity"
    )]
    pub fn between(
        from: Velocity,
        to: Velocity,
        over: SimDuration,
    ) -> Result<Acceleration, AccelerationError> {
        if over.ticks() == 0 {
            return Err(AccelerationError::NoTime);
        }
        let seconds = over.ticks() as f64 / TICKS_PER_SECOND as f64;
        let part = |a: f64, b: f64| finite((b - a) / seconds);
        Ok(Self {
            x: part(from.x(), to.x()),
            y: part(from.y(), to.y()),
            z: part(from.z(), to.z()),
        })
    }

    /// Returns the part along the x-axis, in m/s².
    pub fn x(self) -> f64 {
        self.x
    }

    /// Returns the part along the y-axis, in m/s².
    pub fn y(self) -> f64 {
        self.y
    }

    /// Returns the part along the z-axis (up), in m/s².
    pub fn z(self) -> f64 {
        self.z
    }

    /// The part along the ground: `z` taken out.
    #[must_use]
    pub fn horizontal(self) -> Acceleration {
        Self { z: 0.0, ..self }
    }
}
