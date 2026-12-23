use super::{Noticed, Sense, Tracker};

use game_sim::world::{EntityId, World};
use observation::{PerceivedPosition, SenseKind, Subject};
use quantities::spatial::WorldDistance;

/// One observer's eyes: it reports every creature in the room, the observer included,
/// where it stands (spec 0006, 3a.2).
///
/// It reads the world without changing it, and numbers the creatures it sees by first
/// sighting, so each keeps one presence number for this observer while it exists.
pub struct Sight {
    /// Whose eyes these are.
    pub observer: EntityId,
    /// How sight tells apart the creatures they have seen: each one's presence number,
    /// given by first sighting.
    pub tracker: Tracker,
}

impl Sight {
    /// The eyes of `observer`, which has seen nothing yet.
    pub fn new(observer: EntityId) -> Self {
        Self {
            observer,
            tracker: Tracker::new(),
        }
    }
}

impl Sense for Sight {
    fn kind(&self) -> SenseKind {
        SenseKind::Sight
    }

    fn observer(&self) -> EntityId {
        self.observer
    }

    // THROWAWAY until 4: …   and the cost note, as before
    fn notice(&mut self, world: &World) -> Vec<Noticed> {
        world
            .creatures()
            .map(|(entity, at)| Noticed {
                subject: Subject::Presence(self.tracker.number_for(entity)),
                position: PerceivedPosition::At {
                    at,
                    precision: WorldDistance::ZERO,
                },
                features: Vec::new(),
            })
            .collect()
    }
}
