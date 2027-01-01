//! What the world tells about a creature, read-only: its body and pose (spec 0184, 4.2), what
//! it moves by, what its body met, and how it senses.

use anatomy::Body;
use form::Pose;
use sense_kind::SenseKind;

use super::{Contacts, EntityId, Physique, SenseAbility, World, jumping};

impl World {
    /// What the creature with `id` moves by, from its body; `None` for an unknown id.
    pub fn physique_of(&self, id: EntityId) -> Option<&Physique> {
        self.creatures.get(&id).map(|creature| &creature.physique)
    }

    /// The body of the creature with `id`; `None` for an unknown id.
    pub fn body_of(&self, id: EntityId) -> Option<&Body> {
        self.creatures.get(&id).map(|creature| &creature.body)
    }

    /// The intended pose of the creature with `id` after the last step, or at rest before the
    /// first, in the world's axes from its capsule's feet; `None` for an unknown id. The
    /// actual pose equals it until 4.3 (Decision 0157-2 point 3).
    pub fn pose_of(&self, id: EntityId) -> Option<&Pose> {
        self.creatures
            .get(&id)
            .map(|creature| creature.poser.pose())
    }

    /// How far the creature with `id`'s held jump is charged, 0 to 1, for the pose; `None` for
    /// an unknown id or no jump held.
    pub fn charge_of(&self, id: EntityId) -> Option<f64> {
        self.creatures
            .get(&id)
            .and_then(|creature| jumping::charge(&creature.jump))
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
}
