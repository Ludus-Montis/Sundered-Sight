use super::{ImpulseError, Mass, Velocity};
use crate::spatial::Direction;

/// A push given all at once: a vector in newton-seconds, every part finite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Impulse {
    x: f64,
    y: f64,
    z: f64,
}

impl Impulse {
    /// Creates an impulse of `x`, `y` and `z` newton-seconds along each axis.
    ///
    /// # Errors
    /// - [`ImpulseError::NotFinite`] if any part is NaN or infinite.
    pub fn from_newton_seconds(x: f64, y: f64, z: f64) -> Result<Impulse, ImpulseError> {
        if [x, y, z].iter().all(|v| v.is_finite()) {
            Ok(Self { x, y, z })
        } else {
            Err(ImpulseError::NotFinite)
        }
    }

    /// The impulse of `newton_seconds` along `direction`; a value that isn't finite gives none.
    pub fn along(direction: Direction, newton_seconds: f64) -> Impulse {
        let size = if newton_seconds.is_finite() {
            newton_seconds
        } else {
            0.0
        };
        let [x, y, z] = direction.parts().map(|v| v * size);
        Self { x, y, z }
    }

    /// Returns the part along the x-axis, in newton-seconds.
    pub fn x(self) -> f64 {
        self.x
    }

    /// Returns the part along the y-axis, in newton-seconds.
    pub fn y(self) -> f64 {
        self.y
    }

    /// Returns the part along the z-axis, in newton-seconds.
    pub fn z(self) -> f64 {
        self.z
    }

    /// The change of velocity this impulse gives `mass`: the impulse over the mass.
    pub fn over(self, mass: Mass) -> Velocity {
        let kg = mass.kilograms();
        Velocity::clamped(self.x / kg, self.y / kg, self.z / kg)
    }
}
