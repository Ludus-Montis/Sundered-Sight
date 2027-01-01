use super::BodyExtent;
use crate::{motion::Mass, spatial::WorldDistance};

/// The capsule that carries a creature's hips (Decision 0184-1): its size, how high it steps,
/// and its mass. Authored in content until anatomy gives it (4.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capsule {
    /// Its standing height, from its feet to the top of its head.
    pub height: WorldDistance,
    /// From its centre to its side: it never comes nearer a wall than this.
    pub radius: WorldDistance,
    /// The most it can climb or drop in one step.
    pub step_height: WorldDistance,
    /// How much it weighs: a push or its legs change its velocity by this much less.
    pub mass: Mass,
}

impl Capsule {
    /// The capsule's extent as it stands now; postures (#74) will change it.
    pub(super) fn extent(&self) -> BodyExtent {
        BodyExtent {
            height: self.height,
            step_height: self.step_height,
            radius: self.radius,
        }
    }
}
