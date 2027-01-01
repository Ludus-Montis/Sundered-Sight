use form::Pose;
use game_sim::{
    intent::Intent,
    world::{EntityId, World, WorldError},
};
use perception::{Knowledge, Perception};
use senses::{BodySense, Sense, Sight, Touch};
use view::{Belief, BeliefId};

/// What perceives and acts through a creature, from outside the world: its senses, its
/// perception, and its body's intent (Decisions 0086-1, 0095-5). The same for any creature
/// that senses and acts; where its intents come from is its driver's business (#76).
pub(crate) struct Actor {
    /// The creature it perceives and acts through.
    body: EntityId,
    /// Its senses, run in this order each tick: its body sense, so its own body is its first
    /// belief (Decision 0184-14), then sight and touch; later, what the body's abilities give it
    /// (Decision 0018-2, #57).
    senses: Vec<Box<dyn Sense>>,
    /// What it believes, from what its senses observe.
    perception: Perception,
}

impl Actor {
    /// An actor for `body`, seeing, touching and feeling its own body, knowing `knowledge` and
    /// believing in nothing yet.
    pub(crate) fn new(body: EntityId, knowledge: Knowledge) -> Self {
        Self {
            body,
            senses: vec![
                Box::new(BodySense::new(body)),
                Box::new(Sight::new(body)),
                Box::new(Touch::new(body)),
            ],
            perception: Perception::knowing(knowledge),
        }
    }

    /// The creature it acts through.
    pub(crate) fn body(&self) -> EntityId {
        self.body
    }

    /// Sets what its body tries to do, from the next tick.
    ///
    /// # Errors
    /// - [`WorldError::UnknownEntity`] if its body isn't a creature in `world`.
    pub(crate) fn intend(&self, world: &mut World, intent: Intent) -> Result<(), WorldError> {
        world.set_intent(self.body, intent)
    }

    /// One tick's sensing: every sense observes `world`, and perception believes each
    /// observation.
    ///
    /// Cost: O(c log n) in c things noticed and n beliefs, from perception's lookups.
    ///
    /// # Errors
    /// - [`WorldError::UnknownEntity`] if its body isn't a creature in `world`.
    pub(crate) fn sense(&mut self, world: &World) -> Result<(), WorldError> {
        for sense in &mut self.senses {
            for observation in sense.observe(world)? {
                self.perception.believe(&observation);
            }
        }
        Ok(())
    }

    /// Every belief it holds, in `BeliefId` order.
    pub(crate) fn beliefs(&self) -> impl Iterator<Item = Belief> + '_ {
        self.perception.beliefs()
    }

    /// Its own body's latest pose, as it feels it, and the belief it belongs to.
    pub(crate) fn own_pose(&self) -> Option<(BeliefId, &Pose)> {
        self.perception.own_pose()
    }
}
