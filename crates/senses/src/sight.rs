use super::{RegionWatch, Sense, Tracker, appearance_features::appearance_features};

use form::sample_spacing;
use game_sim::world::{EntityId, World};
use observation::{Noticed, PerceivedPosition, SenseKind};
use quantities::spatial::WorldDistance;

/// One observer's eyes: it reports every creature in the room but its observer, where it
/// stands (spec 0006, 3a.2; spec 0184, 4.2 R24: the observer's own body is its body sense's),
/// then the terrain's regions when they are new to it (3a.4).
///
/// It reads the world without changing it, and numbers the creatures it sees by first
/// sighting, so each keeps one presence number for this observer while it exists.
pub struct Sight {
    /// Whose eyes these are.
    observer: EntityId,
    /// How sight tells apart the creatures they have seen: each one's presence number,
    /// given by first sighting.
    tracker: Tracker,
    /// What these eyes have seen of the terrain, so they look again only when it changes.
    terrain: RegionWatch,
}

impl Sight {
    /// The eyes of `observer`, which has seen nothing yet.
    pub fn new(observer: EntityId) -> Self {
        Self {
            observer,
            tracker: Tracker::new(),
            terrain: RegionWatch::new(),
        }
    }

    // THROWAWAY until 4: sight sees every creature in the world, exactly; slice 4 makes out
    // by apparent size within a vision cone (Decision 0023-1, #84), its range and precision
    // from the creature's sight `SenseAbility`.
    //
    // Cost: O(n log n) time in n creatures (a presence-number lookup each), O(n) space for
    // what is noticed. Creatures come in id order, which is also presence-number order until
    // slice 4 renews numbers, so no sort is needed (spec 0006, 3a.2 R3).
    fn presences(&mut self, world: &World) -> Vec<Noticed> {
        world
            .creatures()
            .filter(|&(entity, _)| entity != self.observer)
            .map(|(entity, at)| Noticed::Presence {
                number: self.tracker.number_for(entity),
                position: PerceivedPosition::At {
                    at,
                    precision: WorldDistance::ZERO,
                },
                features: Vec::new(),
            })
            .collect()
    }
}

impl Sense for Sight {
    fn kind(&self) -> SenseKind {
        SenseKind::Sight
    }

    fn observer(&self) -> EntityId {
        self.observer
    }

    /// The presences in number order, then the terrain's regions in region order, if the
    /// terrain is new to these eyes.
    fn notice(&mut self, world: &World) -> Vec<Noticed> {
        let mut noticed = self.presences(world);
        // THROWAWAY until 4: sight sees terrain only at its own spacing; slice 4 resamples at
        // its acuity.
        let sight = world.ability(self.observer, SenseKind::Sight);
        if let Some(sight) = sight.filter(|_| world.terrain().spacing() == sample_spacing()) {
            let materials = world.materials();
            let look = |material| appearance_features(materials, material, sight);
            noticed.extend(self.terrain.places(world.terrain(), look));
        }
        noticed
    }
}
