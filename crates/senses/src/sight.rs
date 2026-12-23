use std::collections::BTreeMap;

use super::Sense;

use game_sim::world::{EntityId, World, WorldError};
use observation::{Observation, TrackingHandle};

/// One observer's eyes: it reports every creature in the room, the observer included,
/// where it stands (spec 0006, 3a.2).
///
/// It reads the world without changing it, and numbers the creatures it sees by first
/// sighting, so each keeps one tracking handle for this observer while it exists.
pub struct Sight {
    /// Whose eyes these are.
    pub observer: EntityId,
    /// The handle this observer gave each creature it has seen.
    pub handles: BTreeMap<EntityId, TrackingHandle>,
    /// The next handle's number
    pub next: u64,
}

impl Sight {
    /// The eyes of `observer`, which has seen nothing yet.
    pub fn new(observer: EntityId) -> Self {
        Self {
            observer,
            handles: BTreeMap::new(),
            next: 0,
        }
    }
}

impl Sense for Sight {
    pub fn perceive(&mut self, world: &World) -> Result<Vec<Observation>, WorldError> {}
}
