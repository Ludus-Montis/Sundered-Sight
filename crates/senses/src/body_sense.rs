//! The body sense (Decision 0184-14): proprioception, the creature feeling its own body.

use std::sync::Arc;

use game_sim::world::{EntityId, World};
use observation::{Noticed, PerceivedPosition, SenseKind};
use quantities::spatial::WorldDistance;

use super::Sense;

/// One creature's feeling of its own body: each tick, the shape of its parts and elements and
/// its intended pose, exactly, and nobody else's. Every creature has it, needing no ability of
/// its own; exact until injuries numb it (#223).
pub struct BodySense {
    /// Whose body this is.
    observer: EntityId,
}

impl BodySense {
    /// The body sense of `observer`.
    pub fn new(observer: EntityId) -> Self {
        Self { observer }
    }
}

impl Sense for BodySense {
    fn kind(&self) -> SenseKind {
        SenseKind::Body
    }

    fn observer(&self) -> EntityId {
        self.observer
    }

    /// Its own body, where its feet are, exactly.
    ///
    /// Cost: constant; shares the shape by its `Arc` and copies the pose, one small allocation.
    fn notice(&mut self, world: &World) -> Vec<Noticed> {
        let (Some(body), Some(pose), Some(at)) = (
            world.body_of(self.observer),
            world.pose_of(self.observer),
            world.position_of(self.observer),
        ) else {
            return Vec::new();
        };
        vec![Noticed::Body {
            shape: Arc::clone(body.shape()),
            pose: pose.clone(),
            position: PerceivedPosition::At {
                at,
                precision: WorldDistance::ZERO,
            },
        }]
    }
}
