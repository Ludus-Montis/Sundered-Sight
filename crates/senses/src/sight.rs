use std::collections::BTreeMap;

use super::Sense;

use game_sim::world::{EntityId, World, WorldError};
use observation::{Observation, PresenceNumber};

/// One observer's eyes: it reports every creature in the room, the observer included,
/// where it stands (spec 0006, 3a.2).
///
/// It reads the world without changing it, and numbers the creatures it sees by first
/// sighting, so each keeps one presence number for this observer while it exists.
pub struct Sight {
    /// Whose eyes these are.
    pub observer: EntityId,
    /// The presence number this observer gave each creature it has seen.
    pub numbers: BTreeMap<EntityId, PresenceNumber>,
    /// The next presence number
    pub next: u64,
}

impl Sight {
    /// The eyes of `observer`, which has seen nothing yet.
    pub fn new(observer: EntityId) -> Self {
        Self {
            observer,
            numbers: BTreeMap::new(),
            next: 0,
        }
    }
}

impl Sense for Sight {
    pub fn perceive(&mut self, world: &World) -> Result<Vec<Observation>, WorldError> {}
}
