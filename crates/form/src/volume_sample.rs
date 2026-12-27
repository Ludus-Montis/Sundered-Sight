use quantities::spatial::SurfaceDistance;

use crate::look::Look;

/// What is seen at one sample point of a region: how far it is from the nearest surface, and
/// how it looks if solid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeSample {
    /// Negative inside solid, positive in open air.
    pub distance: SurfaceDistance,
    /// How it looks, or `None` in open air.
    pub look: Option<Look>,
}
