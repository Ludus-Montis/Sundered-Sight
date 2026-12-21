//! The simulated game world and its entities.

use std::collections::BTreeMap;

mod body_extent;
mod character;
mod entity_id;
mod movement;
mod physique;
mod spawn_error;
mod world_error;
mod world_footing;

use super::intent::Intent;
use super::motion::Speed;
use super::spatial::{WorldDistance, WorldPosition};
use super::terrain::Terrain;
use super::time::{SimDuration, SimTime};

use body_extent::BodyExtent;
use character::Character;
pub use entity_id::EntityId;
pub use physique::Physique;
pub use spawn_error::SpawnError;
pub use world_error::WorldError;

/// The simulated world: its terrain, its clock and the entities in it.
pub struct World {
    terrain: Terrain,
    now: SimTime,
    characters: BTreeMap<EntityId, Character>,
    next_id: u64,
}

impl World {
    /// Creates a simulated world with the given terrain and at the start time.
    pub fn new(terrain: Terrain) -> Self {
        Self {
            terrain,
            now: SimTime::START,
            characters: BTreeMap::new(),
            next_id: 0,
        }
    }

    /// Returns the world's current simulation time.
    pub fn now(&self) -> SimTime {
        self.now
    }

    /// Advances one tick: every character acts on its intent, in id order, then the clock moves on.
    pub fn step(&mut self) {
        let World {
            terrain,
            characters,
            ..
        } = self;
        for character in characters.values_mut() {
            character.position = movement::next_position(terrain, character);
        }

        self.now = self.now + SimDuration::from_ticks(1);
    }

    /// Returns the position of the character with `id`, if it exists.
    pub fn position_of(&self, id: EntityId) -> Option<WorldPosition> {
        self.characters.get(&id).map(|character| character.position)
    }

    /// Spawns a character standing on the highest terrain surface at `at`'s X/Y that is
    /// within the character's step height of `at`, above or below it.
    ///
    /// # Errors
    ///
    /// - [`SpawnError::NoGround`] if no terrain surface at `at`'s X/Y is within
    ///   `physique.step_height` of `at`.
    /// - [`SpawnError::NoIdsLeft`] if the world has handed out every
    ///   [`EntityId`] it can: `u64::MAX` of them, as the last value is never handed
    ///   out (a known limit, far beyond any expected number of spawns).
    pub fn spawn_character(
        &mut self,
        at: WorldPosition,
        physique: Physique,
    ) -> Result<EntityId, SpawnError> {
        let standing = world_footing::fit_at(&self.terrain, at, physique.extent())
            .ok_or(SpawnError::NoGround)?;

        let character_id = self.allocate_id().ok_or(SpawnError::NoIdsLeft)?;
        self.characters.insert(
            character_id,
            Character {
                position: standing,
                physique,
                intent: Intent::Stand,
            },
        );

        Ok(character_id)
    }

    /// Gives the character with `id` a new intent, replacing its current one. It takes
    /// effect from the next [`step`](Self::step).
    ///
    /// # Errors
    ///
    /// - [`WorldError::UnknownEntity`] if no character has `id`.
    pub fn set_intent(&mut self, id: EntityId, intent: Intent) -> Result<(), WorldError> {
        let character = self
            .characters
            .get_mut(&id)
            .ok_or(WorldError::UnknownEntity)?;
        character.intent = intent;
        Ok(())
    }

    fn allocate_id(&mut self) -> Option<EntityId> {
        let id = EntityId(self.next_id);
        self.next_id = self.next_id.checked_add(1)?;
        Some(id)
    }
}

#[cfg(test)]
#[path = "world.tests.rs"]
mod tests;
