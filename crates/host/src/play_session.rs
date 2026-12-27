use std::time::Duration;

use api::{Command, Session, Update};
use game_sim::{
    intent::Intent,
    world::{EntityId, World, WorldError},
};
use perception::Perception;
use senses::{Sense, Sight};

use super::{Clock, Interpolator, Shown};

/// One player's session: the world, the character it drives, that character's sight and
/// perception, and what the frontend has been shown (Decisions 0020-2, 0095-3).
pub struct PlaySession {
    world: World,
    character: EntityId,
    senses: Vec<Box<dyn Sense>>, // run in this order each tick
    perception: Perception,
    clock: Clock,
    interpolator: Interpolator,
    shown: Shown,
}

impl PlaySession {
    /// The player's session, driving `character` in `world`. It senses once, so the first
    /// updates show where things stand.
    ///
    /// # Errors
    /// - [`WorldError::UnknownEntity`] if `character` isn't a creature in `world` (R5).
    pub fn new(world: World, character: EntityId) -> Result<Self, WorldError> {
        let mut session = Self {
            world,
            character,
            senses: vec![Box::new(Sight::new(character))],
            perception: Perception::new(),
            clock: Clock::default(),
            interpolator: Interpolator::default(),
            shown: Shown::default(),
        };
        session.sense()?; // UnknownEntity if `character` isn't a creature (R5)
        Ok(session)
    }

    fn sense(&mut self) -> Result<(), WorldError> {
        for sense in &mut self.senses {
            for observation in sense.observe(&self.world)? {
                self.perception.believe(&observation);
            }
        }
        self.interpolator.record(self.perception.beliefs());
        Ok(())
    }
}

impl Session for PlaySession {
    fn command(&mut self, command: Command) {
        let intent = match command {
            Command::Move(direction) => Intent::Move(direction),
            Command::Stop => Intent::Stop,
        };
        // The character is a creature (checked in `new`), and nothing removes creatures in 3a.
        let _ = self.world.set_intent(self.character, intent);
    }

    fn advance(&mut self, elapsed: Duration) {
        for _ in 0..self.clock.advance(elapsed) {
            self.world.step();
            let _ = self.sense(); // as above: the character exists
        }
    }

    fn updates(&mut self) -> Vec<Update> {
        self.shown
            .instruct(self.interpolator.between(self.clock.progress()))
    }
}
