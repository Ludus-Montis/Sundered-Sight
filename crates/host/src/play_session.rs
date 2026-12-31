use std::time::Duration;

use super::{Actor, Clock, Interpolator, Shown};
use api::{Command, Session, Update};
use game_sim::{
    intent::Intent,
    world::{EntityId, World, WorldError},
};
use perception::Knowledge;

/// One player's session: the world, the character the player drives, real time, and what
/// the frontend has been shown (Decisions 0020-2, 0095-3, 0095-5).
pub struct PlaySession {
    world: World,
    /// The player's character: the actor the player's commands drive.
    character: Actor,
    clock: Clock,
    interpolator: Interpolator,
    shown: Shown,
}

impl PlaySession {
    /// The player's session, driving `character` in `world`, who knows `knowledge`'s kinds.
    /// It senses once, so the first updates show where things stand.
    ///
    /// # Errors
    /// - [`WorldError::UnknownEntity`] if `character` isn't a creature in `world` (R5).
    pub fn new(
        world: World,
        character: EntityId,
        knowledge: Knowledge,
    ) -> Result<Self, WorldError> {
        let mut session = Self {
            world,
            character: Actor::new(character, knowledge),
            clock: Clock::default(),
            interpolator: Interpolator::default(),
            shown: Shown::default(),
        };
        session.sense()?; // UnknownEntity if `character` isn't a creature (R5)
        Ok(session)
    }

    /// One tick's sensing: the character senses the world, and the interpolator records
    /// where it now believes things are.
    fn sense(&mut self) -> Result<(), WorldError> {
        self.character.sense(&self.world)?;
        self.interpolator.record(self.character.beliefs());
        Ok(())
    }
}

impl Session for PlaySession {
    fn command(&mut self, command: Command) {
        let intent = match command {
            Command::Move(direction) => Intent::Move(direction),
            Command::Stop => Intent::Stop,
        };
        // Can't fail while the character keeps its body, a creature `new` checked; what a
        // session does once that link can break (death, possession) is #27 and #30.
        let _ = self.character.intend(&mut self.world, intent);
    }

    fn advance(&mut self, elapsed: Duration) {
        for _ in 0..self.clock.advance(elapsed) {
            self.world.step();
            let _ = self.sense(); // as in `command`: the character keeps its body (#27, #30)
        }
    }

    fn updates(&mut self) -> Vec<Update> {
        self.shown
            .instruct(self.interpolator.between(self.clock.progress()))
    }
}
