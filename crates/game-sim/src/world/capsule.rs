use super::{BodyExtent, tuning::KNEE_SHARE};
use crate::{motion::Mass, spatial::WorldDistance};

/// The capsule that carries a creature's hips (Decision 0184-1): its size and its mass.
/// Authored in content until anatomy gives it (4.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capsule {
    /// Its standing height, from its feet to the top of its head.
    pub height: WorldDistance,
    /// From its centre to its side: it never comes nearer a wall than this.
    pub radius: WorldDistance,
    /// How much it weighs: a push or its legs change its velocity by this much less.
    pub mass: Mass,
}

impl Capsule {
    /// The most it climbs or drops in one step: its knee height, a share of its height until
    /// anatomy gives its knees (spec 0184, 4.1 point 10).
    pub fn step_height(&self) -> WorldDistance {
        WorldDistance::from_metres(self.height.metres() * KNEE_SHARE).unwrap_or(WorldDistance::ZERO)
    }

    /// The capsule's extent with its legs tucked up by `tuck` metres, its head where it
    /// stands: 0 standing. Postures (#74) will change it.
    pub(super) fn extent(&self, tuck: f64) -> BodyExtent {
        let height = WorldDistance::from_metres(self.height.metres() - tuck).unwrap_or(self.height);
        BodyExtent {
            height,
            step_height: self.step_height(),
            radius: self.radius,
        }
    }
}
