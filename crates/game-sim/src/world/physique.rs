use super::BodyExtent;
use crate::motion::Speed;
use crate::spatial::WorldDistance;

/// A creature's body, as movement uses it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Physique {
    /// Its standing height, from its feet to the top of its head.
    pub height: WorldDistance,
    /// The most it can climb or drop in one step.
    pub step_height: WorldDistance,
    /// How fast it walks.
    pub walking_speed: Speed,
}

impl Physique {
    /// The body's extent as it stands now; postures (#74) will change it.
    pub(super) fn extent(&self) -> BodyExtent {
        BodyExtent {
            height: self.height,
            step_height: self.step_height,
        }
    }
}
