use form::{Feature, PerceivedColour};
use game_sim::materials::{MaterialId, Materials};

/// What sight makes out of `material`: its appearance's colour, as sight sees colour
/// (Decisions 0094-1, 0094-2). Nothing in open air, or of a material the table doesn't hold.
/// Never hardness, solidity or what the material is: those aren't sight's to know.
pub(crate) fn colour_of(materials: &Materials, material: Option<MaterialId>) -> Vec<Feature> {
    let appearance = material
        .and_then(|material| materials.material(material))
        .and_then(|material| materials.appearance(material.appearance));
    appearance
        .map(|appearance| {
            let colour = appearance.colour;
            Feature::Colour(PerceivedColour::from_srgb([
                colour.red,
                colour.green,
                colour.blue,
            ]))
        })
        .into_iter()
        .collect()
}
