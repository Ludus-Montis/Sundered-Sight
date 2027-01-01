//! The simulated game world and its entities.

mod acuity;
mod advance;
mod airborne;
mod body_contact;
mod body_extent;
mod capsule;
mod contact;
mod creature;
mod entity_id;
mod jumping;
mod legs;
mod mantle;
mod motion;
mod movement;
mod physique;
mod sense_ability;
mod spawn_error;
mod trial;
pub mod tuning;
mod world_error;
mod world_footing;

use std::collections::BTreeMap;

use sense_kind::SenseKind;

pub use acuity::Acuity;
pub use airborne::GRAVITY;
pub use capsule::Capsule;
pub use contact::{Contact, Contacts};
pub use entity_id::EntityId;
pub use motion::Motion;
pub use physique::Physique;
pub use sense_ability::SenseAbility;
pub use spawn_error::SpawnError;
pub use trial::{JumpStyle, Trial};
pub use world_error::WorldError;

use super::{
    intent::Intent,
    materials::{MaterialId, Materials},
    terrain::{Terrain, TerrainError},
};
use crate::{
    motion::Impulse,
    spatial::{Direction, WorldBounds, WorldPosition},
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
            advance::advance(terrain, creature);
        }

        self.now = self.now + SimDuration::from_ticks(1);
    }

    /// Returns the position of the creature with `id`, if it exists: where its feet are.
    pub fn position_of(&self, id: EntityId) -> Option<WorldPosition> {
        self.motion_of(id).map(|motion| motion.position)
    }

    /// How the capsule of the creature with `id` moves (Decision 0184-1): where it is, its
    /// velocity, whether it stands on the ground, and its facing. `None` for an unknown id.
    pub fn motion_of(&self, id: EntityId) -> Option<Motion> {
        self.creatures.get(&id).map(|creature| creature.motion)
    }

    /// Pushes the creature with `id`: its velocity changes at once by `impulse` over its mass
    /// (spec 0184, 4.1 point 4), and its legs then work it back to what it intends. A push
    /// with an upward part lifts it off the ground.
    ///
    /// # Errors
    ///
    /// - [`WorldError::UnknownEntity`] if no creature has `id`.
    pub fn push(&mut self, id: EntityId, impulse: Impulse) -> Result<(), WorldError> {
        let creature = self
            .creatures
            .get_mut(&id)
            .ok_or(WorldError::UnknownEntity)?;
        let motion = &mut creature.motion;
        motion.velocity = motion
            .velocity
            .plus(impulse.over(creature.physique.capsule.mass));
        if motion.velocity.z() > 0.0 {
            motion.on_ground = false;
        }
        Ok(())
    }

    /// The press of a jump for the creature with `id` (spec 0184, 4.1 point 2): holding it
    /// sets the push, from a hop to its legs' full push.
    ///
    /// # Errors
    ///
    /// - [`WorldError::UnknownEntity`] if no creature has `id`.
    pub fn begin_jump(&mut self, id: EntityId) -> Result<(), WorldError> {
        jumping::press(self.creature_mut(id)?);
        Ok(())
    }

    /// The release of a jump for the creature with `id`: it launches with the push its hold
    /// set, if it is on the ground or left it within two ticks. A release with no press, or
    /// later in the air, does nothing.
    ///
    /// # Errors
    ///
    /// - [`WorldError::UnknownEntity`] if no creature has `id`.
    pub fn jump(&mut self, id: EntityId) -> Result<(), WorldError> {
        jumping::release(self.creature_mut(id)?);
        Ok(())
    }

    // THROWAWAY until the owner chooses (spec 0184, 4.1 point 3).
    /// How the creature with `id`'s jump and walking are being tried; `None` for an unknown id.
    pub fn trial_of(&self, id: EntityId) -> Option<Trial> {
        self.creatures.get(&id).map(|creature| creature.trial)
    }

    // THROWAWAY until the owner chooses (spec 0184, 4.1 point 3).
    /// Tries the creature with `id`'s jump and walking as `trial` says.
    ///
    /// # Errors
    ///
    /// - [`WorldError::UnknownEntity`] if no creature has `id`.
    pub fn set_trial(&mut self, id: EntityId, trial: Trial) -> Result<(), WorldError> {
        self.creature_mut(id)?.trial = trial;
        Ok(())
    }

    /// The creature with `id`, to change.
    fn creature_mut(&mut self, id: EntityId) -> Result<&mut Creature, WorldError> {
        self.creatures.get_mut(&id).ok_or(WorldError::UnknownEntity)
    }

    /// Spawns a creature with its feet at `at`, facing north (+y), if its body fits there. It
    /// stands if `at` is on a surface, and otherwise falls from there (spec 0184, 4.1 point 1;
    /// #57).
    ///
    /// # Errors
    ///
    /// - [`SpawnError::NoRoom`] if its body would overlap solid at `at`.
    /// - [`SpawnError::NoIdsLeft`] if the world has handed out every
    ///   [`EntityId`] it can: `u64::MAX` of them, as the last value is never handed
    ///   out (a known limit, far beyond any expected number of spawns).
    pub fn spawn_creature(
        &mut self,
        at: WorldPosition,
        physique: Physique,
    ) -> Result<EntityId, SpawnError> {
        let creature = Creature::fresh(&self.terrain, at, physique, Trial::default())
            .ok_or(SpawnError::NoRoom)?;
        let creature_id = self.allocate_id().ok_or(SpawnError::NoIdsLeft)?;
        self.creatures.insert(creature_id, creature);
        Ok(creature_id)
    }

    // THROWAWAY with the development commands (spec 0184, 4.1 point 12): a respawn rule of the
    // game's own replaces it, if one is wanted.
    /// Puts the creature with `id` back at `at` as if freshly spawned there: at rest, facing
    /// north, meaning no move, its body and trial kept.
    ///
    /// # Errors
    ///
    /// - [`WorldError::UnknownEntity`] if no creature has `id`.
    /// - [`WorldError::NoRoom`] if its body would overlap solid at `at`; it stays as it was.
    pub fn reset_creature(&mut self, id: EntityId, at: WorldPosition) -> Result<(), WorldError> {
        let creature = self.creature_mut(id)?;
        let (physique, trial) = (creature.physique.clone(), creature.trial);
        let fresh =
            Creature::fresh(&self.terrain, at, physique, trial).ok_or(WorldError::NoRoom)?;
        *self.creature_mut(id)? = fresh;
        Ok(())
    }

    /// What the body of the creature with `id` met on the last step, or when it was spawned:
    /// state for touch to read (Decision 0130-3). `None` if no creature has `id`.
    pub fn contacts_of(&self, id: EntityId) -> Option<Contacts> {
        self.creatures.get(&id).map(|creature| creature.contacts)
    }

    /// The effective ability of the creature with `id` in `sense`: the one place every rule
    /// asks how it senses (Decisions 0018-2, 0169-6), so modifiers and growth can arrive behind
    /// it. `None` if no creature has `id`, or it lacks `sense`.
    pub fn ability(&self, id: EntityId, sense: SenseKind) -> Option<SenseAbility> {
        self.creatures
            .get(&id)
            .and_then(|creature| creature.physique.senses.get(&sense).copied())
    }

    /// Every creature, with where it stands, in id order: read-only state for the senses
    /// (Decision 0086-1).
    pub fn creatures(&self) -> impl Iterator<Item = (EntityId, WorldPosition)> + '_ {
        self.creatures
            .iter()
            .map(|(&id, creature)| (id, creature.motion.position))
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

    /// Tells the creature with `id` to look along `towards`'s horizontal part: it turns to face
    /// that way, not its move, from the next [`step`](Self::step), and walks any way, slower
    /// sideways and backwards (spec 0184, 4.1 point 9). A look straight up or down changes
    /// nothing.
    ///
    /// # Errors
    ///
    /// - [`WorldError::UnknownEntity`] if no creature has `id`.
    pub fn look(&mut self, id: EntityId, towards: Direction) -> Result<(), WorldError> {
        let creature = self.creature_mut(id)?;
        if let Ok(level) = Direction::from_components(towards.x(), towards.y(), 0.0) {
            creature.look = Some(level);
        }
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
