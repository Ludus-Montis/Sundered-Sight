use super::DirectionError;

/// A direction in world space: a vector of length one.
///
/// The length is one to within floating-point rounding, not exactly, so compare
/// directions with a tolerance rather than `==`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Direction {
    x: f64,
    y: f64,
    z: f64,
}

impl Direction {
    /// Create a direction pointing the same way as the vector `(x, y, z)`.
    ///
    /// The vector may have any non-zero length: it is scaled to length one, so
    /// `(3, 4, 0)` gives `(0.6, 0.8, 0)`. A part much smaller than the largest can
    /// round to zero.
    ///
    /// # Errors
    /// - [`DirectionError::NotFinite`] if any part is NaN or infinite.
    /// - [`DirectionError::Zero`] if every part is zero (`-0.0` included), so there is
    ///   no direction to point in.
    pub fn from_components(x: f64, y: f64, z: f64) -> Result<Self, DirectionError> {
        let axes = [x, y, z];
        if !axes.iter().all(|&v| v.is_finite()) {
            Err(DirectionError::NotFinite)
        } else if axes.iter().all(|&v| v == 0.0) {
            Err(DirectionError::Zero)
        } else {
            // Dividing by the largest magnitude first puts the length between 1 and √3,
            // so squaring can neither overflow nor underflow. Only `/`, `*`, `+` and
            // `sqrt` are used: IEEE 754 rounds them exactly, so results are the same on
            // every platform (unlike `hypot`).
            let max = axes.iter().map(|v| v.abs()).fold(0.0, f64::max);
            let scaled = axes.map(|v| v / max);
            let length = scaled.iter().map(|v| v * v).sum::<f64>().sqrt();
            let [x, y, z] = scaled.map(|v| v / length);
            Ok(Self { x, y, z })
        }
    }

    /// Return the parts of the unit vector as `[x, y, z]`, each between -1 and 1.
    ///
    /// An array, so the same operation can be applied to every axis with `map`.
    pub(crate) fn parts(self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }

    /// Return the x part of the unit vector, between -1 and 1.
    pub fn x(self) -> f64 {
        self.x
    }

    /// Return the y part of the unit vector, between -1 and 1.
    pub fn y(self) -> f64 {
        self.y
    }

    /// Return the z part of the unit vector, between -1 and 1.
    pub fn z(self) -> f64 {
        self.z
    }
}

#[cfg(test)]
#[path = "direction.tests.rs"]
mod tests;
