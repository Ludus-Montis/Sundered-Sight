use form::{Feature, PerceivedColour};
use game_sim::{
    materials::{MaterialId, Materials},
    world::SenseAbility,
};

use super::banding::felt_as;

/// What sight makes out of `material`: its appearance's colour, as sight sees colour
/// (Decisions 0094-1, 0094-2), then how it looks as if it would feel, its appearance's
/// apparent feel at `sight`'s acuity (Decision 0130-4). Nothing in open air, or of a material
/// the table doesn't hold. Never the material's own feel, solidity or what it is: those aren't
/// sight's to know, so chalk looks as hard as the rock it looks like.
pub(crate) fn look_of(
    materials: &Materials,
    material: Option<MaterialId>,
    sight: SenseAbility,
) -> Vec<Feature> {
    let Some(appearance) = material
        .and_then(|material| materials.material(material))
        .and_then(|material| materials.appearance(material.appearance))
    else {
        return Vec::new();
    };
    let colour = appearance.colour;
    let mut look = vec![Feature::Colour(PerceivedColour::from_srgb([
        colour.red,
        colour.green,
        colour.blue,
    ]))];
    look.extend(felt_as(appearance.feel, sight.acuity));
    look
}
