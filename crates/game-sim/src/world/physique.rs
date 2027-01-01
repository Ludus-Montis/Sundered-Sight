use std::collections::BTreeMap;

use sense_kind::SenseKind;

use super::{Capsule, SenseAbility, jumping};
use crate::{
    motion::{Force, Speed, TurnRate},
    spatial::WorldDistance,
};

/// A creature's body, as movement and the senses use it.
#[derive(Debug, Clone, PartialEq)]
pub struct Physique {
    /// The capsule that carries it (Decision 0184-1).
    pub capsule: Capsule,
    /// How fast it walks.
    pub walking_speed: Speed,
    /// How fast it runs, when told to (spec 0184, 4.1 point 14): no slower than its walk.
    pub running_speed: Speed,
    /// How hard its legs push (spec 0184, 4.1 point 8): with its mass, how quickly it speeds
    /// up, slows down and recovers from a push.
    pub strength: Force,
    /// How fast it turns to face where it means to go (spec 0184, 4.1 point 7).
    pub turn_rate: TurnRate,
    /// Its senses, each with its ability (Decisions 0018-2, 0169-6): a sense not here is one it
    /// lacks. One for the whole body until anatomy gives each sensing part its own (#141).
    pub senses: BTreeMap<SenseKind, SenseAbility>,
}

impl Physique {
    /// How high its full jump lifts its feet: its centre's rise, the push over the mass, and
    /// its legs' tuck (spec 0184, 4.1 point 10).
    pub fn jump_clearance(&self) -> WorldDistance {
        WorldDistance::from_metres(jumping::clearance(self)).unwrap_or(WorldDistance::ZERO)
    }
}
