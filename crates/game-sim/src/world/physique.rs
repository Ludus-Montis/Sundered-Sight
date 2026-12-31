use std::collections::BTreeMap;

use sense_kind::SenseKind;

use super::{Capsule, SenseAbility};
use crate::motion::{Force, Speed, TurnRate};

/// A creature's body, as movement and the senses use it.
#[derive(Debug, Clone, PartialEq)]
pub struct Physique {
    /// The capsule that carries it (Decision 0184-1).
    pub capsule: Capsule,
    /// How fast it walks.
    pub walking_speed: Speed,
    /// How hard its legs push (spec 0184, 4.1 point 8): with its mass, how quickly it speeds
    /// up, slows down and recovers from a push.
    pub strength: Force,
    /// How fast it turns to face where it means to go (spec 0184, 4.1 point 7).
    pub turn_rate: TurnRate,
    /// Its senses, each with its ability (Decisions 0018-2, 0169-6): a sense not here is one it
    /// lacks. One for the whole body until anatomy gives each sensing part its own (#141).
    pub senses: BTreeMap<SenseKind, SenseAbility>,
}
