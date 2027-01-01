use super::BodyExtent;
use crate::{motion::Mass, spatial::WorldDistance};

/// The capsule that carries a creature's hips (Decision 0184-1): its size and its mass, all
/// from its body (spec 0184, 4.2 point 6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capsule {
    /// Its standing height, from its feet to the top of its head.
    pub height: WorldDistance,
    /// From its centre to its side: it never comes nearer a wall than this. It holds the
    /// trunk and head, leaned; the arms and legs reach past it until 4.3 (point 5).
    pub radius: WorldDistance,
    /// How much it weighs: a push or its legs change its velocity by this much less.
    pub mass: Mass,
    /// The most it climbs or drops in one step: its knee's height (spec 0184, 4.1 point 10).
    pub step_height: WorldDistance,
}

impl Capsule {
    /// The capsule's extent with its legs tucked up by `tuck`, its head where it stands: none
    /// standing. Postures (#74) will change it.
    pub(super) fn extent(&self, tuck: WorldDistance) -> BodyExtent {
        BodyExtent {
            height: self.height.less(tuck),
            step_height: self.step_height,
            radius: self.radius,
        }
    }
}
