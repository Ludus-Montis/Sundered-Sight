use quantities::spatial::WorldPosition;

use crate::look::Look;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Top {
    pub at: WorldPosition,
    pub look: Look,
}
