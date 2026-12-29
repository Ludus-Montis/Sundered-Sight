use super::{BodyExtent, TouchAcuity};
use crate::{motion::Speed, spatial::WorldDistance};

/// A creature's body, as movement and touch use it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Physique {
    /// Its standing height, from its feet to the top of its head.
    pub height: WorldDistance,
    /// The most it can climb or drop in one step.
    pub step_height: WorldDistance,
    /// How fast it walks.
    pub walking_speed: Speed,
    /// From its centre to its side: it never comes nearer a wall than this.
    pub radius: WorldDistance,
    /// How finely it feels hardness (Decision 0018-2): one acuity for the whole body until
    /// anatomy gives each part its own (#141).
    pub touch: TouchAcuity,
}

impl Physique {
    /// The body's extent as it stands now; postures (#74) will change it.
    pub(super) fn extent(&self) -> BodyExtent {
        BodyExtent {
            height: self.height,
            step_height: self.step_height,
            radius: self.radius,
        }
    }
}
