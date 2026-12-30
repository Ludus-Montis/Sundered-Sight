//! The simulated game world and its entities.

mod acuity;
mod body_contact;
mod body_extent;
mod contact;
mod creature;
mod entity_id;
mod movement;
mod physique;
mod sense_ability;
mod spawn_error;
mod world_error;
mod world_footing;

use std::collections::BTreeMap;

pub use acuity::Acuity;
pub use contact::{Contact, Contacts};
pub use entity_id::EntityId;
pub use physique::Physique;
pub use sense_ability::SenseAbility;
pub use spawn_error::SpawnError;
pub use world_error::WorldError;

use super::{
    intent::Intent,
    materials::{MaterialId, Materials},
    terrain::{Terrain, TerrainError},
};
use crate::{
    spatial::{WorldBounds, WorldPosition},
    time::{SimDuration, SimTime},
};
use body_extent::BodyExtent;
use creature::Creature;

/// The simulated world: its terrain and what it is made of, its clock and the entities in it.
pub struct World {
    terrain: Terrain,
    /// The materials the terrain's ids name (Decision 0021-3).
    materials: Materials,
    now: SimTime,
    creatures: BTreeMap<EntityId, Creature>,
    next_id: u64,
}

impl World {
    /// Creates a simulated world of `terrain`, made of `materials`, at the start time.
    pub fn new(terrain: Terrain, materials: Materials) -> Self {
        Self {
            terrain,
            materials,
            now: SimTime::START,
            creatures: BTreeMap::new(),
            next_id: 0,
        }
    }

    /// Returns the world's current simulation time.
    pub fn now(&self) -> SimTime {
        self.now
    }

    /// Advances one tick: every creature acts on its intent, in id order, then the clock moves on.
    pub fn step(&mut self) {
        let World {
            terrain, creatures, ..
        } = self;
        for creature in creatures.values_mut() {
            let stride = movement::next_stride(terrain, creature);
            creature.position = stride.position;
            creature.contacts = Contacts {
                underfoot: body_contact::underfoot(terrain, stride.position),
                pressed: stride.pressed,
            };
        }

        self.now = self.now + SimDuration::from_ticks(1);
    }

    /// Returns the position of the creature with `id`, if it exists.
    pub fn position_of(&self, id: EntityId) -> Option<WorldPosition> {
        self.creatures.get(&id).map(|creature| creature.position)
    }

    /// Spawns a creature standing on the highest terrain surface at `at`'s X/Y that is
    /// within the creature's step height of `at`, above or below it.
    ///
    /// # Errors
    ///
    /// - [`SpawnError::NoGround`] if no terrain surface at `at`'s X/Y is within
    ///   `physique.step_height` of `at`.
    /// - [`SpawnError::NoIdsLeft`] if the world has handed out every
    ///   [`EntityId`] it can: `u64::MAX` of them, as the last value is never handed
    ///   out (a known limit, far beyond any expected number of spawns).
    pub fn spawn_creature(
        &mut self,
        at: WorldPosition,
        physique: Physique,
    ) -> Result<EntityId, SpawnError> {
        let standing = world_footing::fit_at(&self.terrain, at, physique.extent())
            .ok_or(SpawnError::NoGround)?;

        let creature_id = self.allocate_id().ok_or(SpawnError::NoIdsLeft)?;
        self.creatures.insert(
            creature_id,
            Creature {
                position: standing,
                physique,
                intent: Intent::Stop,
                contacts: Contacts {
                    underfoot: body_contact::underfoot(&self.terrain, standing),
                    pressed: None,
                },
            },
        );

        Ok(creature_id)
    }

    /// What the body of the creature with `id` met on the last step, or when it was spawned:
    /// state for touch to read (Decision 0130-3). `None` if no creature has `id`.
    pub fn contacts_of(&self, id: EntityId) -> Option<Contacts> {
        self.creatures.get(&id).map(|creature| creature.contacts)
    }

    /// The effective touch of the creature with `id`: the one place every rule asks how it
    /// feels (Decision 0018-2), so modifiers and growth can arrive behind it. `None` if no
    /// creature has `id`.
    pub fn touch_of(&self, id: EntityId) -> Option<SenseAbility> {
        self.creatures
            .get(&id)
            .map(|creature| creature.physique.touch)
    }

    /// The effective sight of the creature with `id`, as `touch_of` is for touch. `None` if
    /// no creature has `id`.
    pub fn sight_of(&self, id: EntityId) -> Option<SenseAbility> {
        self.creatures
            .get(&id)
            .map(|creature| creature.physique.sight)
    }

    /// Every creature, with where it stands, in id order: read-only state for the senses
    /// (Decision 0086-1).
    pub fn creatures(&self) -> impl Iterator<Item = (EntityId, WorldPosition)> + '_ {
        self.creatures
            .iter()
            .map(|(&id, creature)| (id, creature.position))
    }

    /// The world's terrain, read-only: what senses read it through (Decision 0108-4).
    pub fn terrain(&self) -> &Terrain {
        &self.terrain
    }

    /// The materials the world is made of, read-only, for senses.
    pub fn materials(&self) -> &Materials {
        &self.materials
    }

    // THROWAWAY until Step E: digging and deposition through the world's rules.
    /// Makes all terrain inside `bounds` solid `material`, and raises the terrain's revision.
    ///
    /// Creatures aren't moved: one caught inside the fill stays where it was.
    ///
    /// # Errors
    /// - [`TerrainError::NoVolume`] if `bounds` has zero thickness on any axis; nothing
    ///   changes.
    pub fn fill(&mut self, bounds: WorldBounds, material: MaterialId) -> Result<(), TerrainError> {
        self.terrain.fill(bounds, material)
    }

    /// Gives the creature with `id` a new intent, replacing its current one. It takes
    /// effect from the next [`step`](Self::step).
    ///
    /// # Errors
    ///
    /// - [`WorldError::UnknownEntity`] if no creature has `id`.
    pub fn set_intent(&mut self, id: EntityId, intent: Intent) -> Result<(), WorldError> {
        let creature = self
            .creatures
            .get_mut(&id)
            .ok_or(WorldError::UnknownEntity)?;
        creature.intent = intent;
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
