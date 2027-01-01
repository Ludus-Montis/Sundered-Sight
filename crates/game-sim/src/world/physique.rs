use std::collections::BTreeMap;

use anatomy::Body;
use sense_kind::SenseKind;

use super::{Capsule, SenseAbility, jumping};
use crate::{
    motion::{Force, Speed, TurnRate},
    spatial::WorldDistance,
};

/// A creature's body, as movement and the senses use it: every value its body gives
/// (Decision 0184-13), none authored.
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
    /// Its legs: its hips' height.
    pub legs: WorldDistance,
    /// How far a full jump tucks its feet up (spec 0184, 4.1 point 10).
    pub tuck: WorldDistance,
    /// How far above its feet it catches a ledge (spec 0184, 4.1 point 11).
    pub mantle_reach: WorldDistance,
    /// Its senses, each with its ability (Decisions 0018-2, 0169-6): a sense not here is one it
    /// lacks. One for the whole body until anatomy gives each sensing part its own (#141).
    pub senses: BTreeMap<SenseKind, SenseAbility>,
}

impl Physique {
    /// What `body` moves by, with `senses`.
    pub fn of(body: &Body, senses: BTreeMap<SenseKind, SenseAbility>) -> Physique {
        Physique {
            capsule: Capsule {
                height: body.height(),
                radius: body.capsule_radius(),
                mass: body.mass(),
                step_height: body.step_height(),
            },
            walking_speed: body.walking_speed(),
            running_speed: body.running_speed(),
            strength: body.strength(),
            turn_rate: body.turn_rate(),
            legs: body.leg_length(),
            tuck: body.tuck(),
            mantle_reach: body.mantle_reach(),
            senses,
        }
    }

    /// How high its full jump lifts its feet: its centre's rise, the push over the mass, and
    /// its legs' tuck (spec 0184, 4.1 point 10).
    pub fn jump_clearance(&self) -> WorldDistance {
        jumping::clearance(self)
    }
}
