use quantities::spatial::WorldPosition;

use crate::look::Look;

/// A place where solid gives way to open air going up: somewhere to stand, or to draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Top {
    /// Where it is: on a sample column, at the height between samples where the surface lies.
    pub at: WorldPosition,
    /// How the solid beneath it looks.
    pub look: Look,
}
