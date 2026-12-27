use crate::spatial::DistanceError;

#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
pub struct SurfaceDistance {
    metres: f64,
}

impl SurfaceDistance {
    pub fn from_metres(metres: f64) -> Result<SurfaceDistance, DistanceError> {
        if metres.is_finite() {
            Ok(Self { metres })
        } else {
            Err(DistanceError::NotFinite)
        }
    }

    pub fn metres(self) -> f64 {
        self.metres
    }

    pub fn is_solid(self) -> bool {
        self.metres > 0.0
    }
}
