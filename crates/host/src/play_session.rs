use game_sim::world::{EntityId, World, WorldError};
use perception::Perception;
use senses::Sight;

use super::{Clock, Shown};

/// One player's session: the world, the character it drives, that character's sight and
/// perception, and what the frontend has been shown (Decisions 0020-2, 0095-3).
pub struct PlaySession {
    world: World,
    character: EntityId,
    sight: Sight,
    perception: Perception,
    clock: Clock,
    shown: Shown,
}

impl PlaySession {
    pub fn new(world: World, character: EntityId) -> Result<Self, WorldError> {
        let mut session = Self {
            world,
            character,
            sight: Sight::new(character),
            perception: Perception::new(),
            clock: Clock::default(),
            shown: Shown::default(),
        };
        session.look()?; // UnknownEntity if `character` isn't a creature (R5)
        Ok(session)
    }

    fn look(&mut self) -> Result<(), WorldError> {
        sight.perceive(&self.world)?;
        self.perception.observe(&observation);
        self.shown.tick(self.perception.beliefs());
    }
}
