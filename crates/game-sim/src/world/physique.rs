use std::collections::BTreeMap;

use sense_kind::SenseKind;

use super::{BodyExtent, SenseAbility};
use crate::{motion::Speed, spatial::WorldDistance};

/// A creature's body, as movement and the senses use it.
#[derive(Debug, Clone, PartialEq)]
pub struct Physique {
    /// Its standing height, from its feet to the top of its head.
    pub height: WorldDistance,
    /// The most it can climb or drop in one step.
    pub step_height: WorldDistance,
    /// How fast it walks.
    pub walking_speed: Speed,
    /// From its centre to its side: it never comes nearer a wall than this.
    pub radius: WorldDistance,
    /// Its senses, each with its ability (Decisions 0018-2, 0169-6): a sense not here is one it
    /// lacks. One for the whole body until anatomy gives each sensing part its own (#141).
    pub senses: BTreeMap<SenseKind, SenseAbility>,
}

impl Physique {
    /// The body's extent as it stands now; postures (#74) will change it.
    pub(super) fn extent(&self) -> BodyExtent {
        BodyExtent {
            height: self.height,
            step_height: self.step_height,
            radius: self.radius,
        }
    }
}
