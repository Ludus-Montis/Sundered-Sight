use super::{Sense, banding::banded};

use form::Feature;
use game_sim::{
    materials::{MaterialId, Materials},
    world::{Contact, EntityId, SenseAbility, World},
};
use observation::{ContactPart, Noticed, PerceivedPosition, SenseKind};
use quantities::spatial::WorldDistance;

/// One observer's touch (Decision 0130-3): it reports every contact the body has, the ground
/// underfoot and what the body presses against, on every tick, with what it felt there. It
/// doesn't judge what is new; perception does.
pub struct Touch {
    /// Whose touch this is.
    observer: EntityId,
}

impl Touch {
    /// The touch of `observer`.
    pub fn new(observer: EntityId) -> Self {
        Self { observer }
    }
}

impl Sense for Touch {
    fn kind(&self) -> SenseKind {
        SenseKind::Touch
    }

    fn observer(&self) -> EntityId {
        self.observer
    }

    /// The contact underfoot, then the one pressed against, each where the body met it,
    /// exactly, with what touch felt there.
    ///
    /// Cost: constant, at most two contacts; allocates the list and each contact's features.
    fn notice(&mut self, world: &World) -> Vec<Noticed> {
        let (Some(contacts), Some(touch)) = (
            world.contacts_of(self.observer),
            world.touch_of(self.observer),
        ) else {
            return Vec::new();
        };
        [
            (ContactPart::Underfoot, contacts.underfoot),
            (ContactPart::Body, contacts.pressed),
        ]
        .into_iter()
        .filter_map(|(part, contact)| Some((part, contact?)))
        .map(|(part, contact)| noticed(part, contact, world.materials(), touch))
        .collect()
    }
}

/// What touch notices of one `contact` made by `part`.
fn noticed(
    part: ContactPart,
    contact: Contact,
    materials: &Materials,
    touch: SenseAbility,
) -> Noticed {
    Noticed::Contact {
        part,
        position: PerceivedPosition::At {
            at: contact.at,
            precision: WorldDistance::ZERO,
        },
        features: felt(materials, contact.material, touch),
    }
}

/// Every property of `material` touch reaches, each at `touch`'s acuity: the one place that
/// lists them (Decision 0130-3). Hardness now; texture, temperature and weight join here
/// (#142). Nothing for a material the table doesn't hold.
fn felt(materials: &Materials, material: MaterialId, touch: SenseAbility) -> Vec<Feature> {
    materials
        .material(material)
        .and_then(|material| banded(material.feel.hardness.fraction(), touch.acuity))
        .map(Feature::Hardness)
        .into_iter()
        .collect()
}
