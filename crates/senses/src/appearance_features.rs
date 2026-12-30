use form::{Feature, PerceivedColour};
use game_sim::{
    materials::{MaterialId, Materials},
    world::SenseAbility,
};

use super::banding::features_of;

/// The features of `material`'s appearance, made out at `ability`'s acuity: its colour
/// (Decisions 0094-1, 0094-2), then its apparent substance (Decision 0130-4). Nothing in open
/// air, or of a material the table doesn't hold. Never the material's own substance, solidity
/// or what it is, so chalk appears as hard as the rock it looks like. Any sense that makes out
/// appearances reads them here.
pub(crate) fn appearance_features(
    materials: &Materials,
    material: Option<MaterialId>,
    ability: SenseAbility,
) -> Vec<Feature> {
    let Some(appearance) = material
        .and_then(|material| materials.material(material))
        .and_then(|material| materials.appearance(material.appearance))
    else {
        return Vec::new();
    };
    let colour = appearance.colour;
    let mut features = vec![Feature::Colour(PerceivedColour::from_srgb([
        colour.red,
        colour.green,
        colour.blue,
    ]))];
    features.extend(features_of(appearance.substance, ability.acuity));
    features
}
