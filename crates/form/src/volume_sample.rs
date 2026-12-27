use quantities::spatial::SurfaceDistance;

use crate::look::Look;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeSample {
    pub distance: SurfaceDistance,
    pub look: Option<Look>,
}
