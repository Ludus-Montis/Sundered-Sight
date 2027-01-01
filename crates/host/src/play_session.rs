use std::time::Duration;

use super::{
    Actor, Clock, Development, Interpolator, Posed, Shown, development,
    development_line::{self, Reported, Told},
};
use api::{Command, Session, Update};
use game_sim::{
    intent::Intent,
    world::{EntityId, World, WorldError},
};
use perception::Knowledge;
use quantities::spatial::WorldPosition;

/// One player's session: the world, the character the player drives, real time, and what
/// the frontend has been shown (Decisions 0020-2, 0095-3, 0095-5).
pub struct PlaySession {
    world: World,
    /// The player's character: the actor the player's commands drive.
    character: Actor,
    clock: Clock,
    interpolator: Interpolator,
    /// The character's own body's pose between ticks (Decision 0184-14).
    posed: Posed,
    shown: Shown,
    /// What the development commands use (THROWAWAY, spec 0184, 4.1 points 3 and 4).
    development: Development,
    /// What the development line last showed, if anything (THROWAWAY, R13).
    reported: Option<Reported>,
    /// Where the character's feet were as the session began: where a reset puts it back
    /// (THROWAWAY, spec 0184, 4.1 point 12).
    start: WorldPosition,
    /// The build being played, for the development line, if it is named (THROWAWAY, R13).
    build: Option<String>,
    /// The last look and move it was told, for the development line (THROWAWAY, R13).
    told: Told,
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
        let start = world
            .position_of(character)
            .ok_or(WorldError::UnknownEntity)?; // R5, as `sense` below
        let mut session = Self {
            world,
            character: Actor::new(character, knowledge),
            clock: Clock::default(),
            interpolator: Interpolator::default(),
            posed: Posed::default(),
            shown: Shown::default(),
            development: Development::default(),
            reported: None,
            start,
            build: None,
            told: Told::default(),
        };
        session.sense()?; // UnknownEntity if `character` isn't a creature (R5)
        Ok(session)
    }

    // THROWAWAY until 4.3's hits and the owner's choice of jump (spec 0184, 4.1 points 3, 4).
    /// This session, its development commands using `development`, the character in its trial.
    #[must_use]
    pub fn developing_with(mut self, development: Development) -> Self {
        // Can't fail while the character keeps its body, a creature `new` checked (#27, #30).
        let _ = self
            .world
            .set_trial(self.character.body(), development.trial);
        Self {
            development,
            ..self
        }
    }

    // THROWAWAY with the development line (spec 0184, 4.1 R13).
    /// This session, its development line naming the build `label`.
    #[must_use]
    pub fn built(self, label: String) -> Self {
        Self {
            build: Some(label),
            ..self
        }
    }

    /// One tick's sensing: the character senses the world, the interpolator records where it
    /// now believes things are, and its own body's pose is kept to blend.
    fn sense(&mut self) -> Result<(), WorldError> {
        self.character.sense(&self.world)?;
        self.interpolator.record(self.character.beliefs());
        self.posed.record(self.character.own_pose());
        Ok(())
    }
}

impl Session for PlaySession {
    fn command(&mut self, command: Command) {
        let body = self.character.body();
        self.told = match command {
            Command::Move(direction) => Told {
                moving: Some(direction),
                ..self.told
            },
            Command::Stop => Told {
                moving: None,
                ..self.told
            },
            Command::Face(towards) => Told {
                look: Some(towards),
                ..self.told
            },
            Command::Run(running) => Told {
                running,
                ..self.told
            },
            _ => self.told,
        };
        let world = &mut self.world;
        // None of these can fail while the character keeps its body, a creature `new` checked;
        // what a session does once that link can break (death, possession) is #27 and #30.
        let _ = match command {
            Command::Move(direction) => self.character.intend(world, Intent::Move(direction)),
            Command::Stop => self.character.intend(world, Intent::Stop),
            Command::Face(towards) => world.look(body, towards),
            Command::Run(running) => world.run(body, running),
            Command::BeginJump => world.begin_jump(body),
            Command::Jump => world.jump(body),
            Command::Develop(command) => {
                development::apply(world, (body, self.start), self.development, command)
            }
        };
    }

    fn advance(&mut self, elapsed: Duration) {
        for _ in 0..self.clock.advance(elapsed) {
            self.world.step();
            let _ = self.sense(); // as in `command`: the character keeps its body (#27, #30)
        }
    }

    fn updates(&mut self) -> Vec<Update> {
        let progress = self.clock.progress();
        let mut updates = self.shown.instruct(self.interpolator.between(progress));
        updates.extend(self.posed.update(progress));
        let body = self.character.body();
        let build = self.build.as_deref();
        let about = (body, build, self.told);
        updates.extend(development_line::report(
            &self.world,
            about,
            &mut self.reported,
        ));
        updates
    }
}
