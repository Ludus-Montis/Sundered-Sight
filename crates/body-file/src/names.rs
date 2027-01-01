//! The names content gives roles, element kinds, sliders and dimensions: snake case, a side
//! added by mirroring.

use anatomy::{Dimension, ElementKind, Role, Side, Slider};

/// The slider content names `name`, snake case (`leg_muscle`).
pub fn slider_named(name: &str) -> Option<Slider> {
    SLIDERS
        .iter()
        .find(|(named, _)| *named == name)
        .map(|&(_, slider)| slider)
}

/// The name content gives `slider`.
pub(crate) fn name_of(slider: Slider) -> &'static str {
    SLIDERS
        .iter()
        .find(|(_, named)| *named == slider)
        .map_or("a slider", |&(name, _)| name)
}

const SLIDERS: [(&str, Slider); 23] = [
    ("shoulder_width", Slider::ShoulderWidth),
    ("hip_width", Slider::HipWidth),
    ("waist_width", Slider::WaistWidth),
    ("waist_height", Slider::WaistHeight),
    ("leg_length", Slider::LegLength),
    ("knee_height", Slider::KneeHeight),
    ("arm_length", Slider::ArmLength),
    ("chest_depth", Slider::ChestDepth),
    ("chest_size", Slider::ChestSize),
    ("chest_spread", Slider::ChestSpread),
    ("chest_height", Slider::ChestHeight),
    ("chest_projection", Slider::ChestProjection),
    ("belly_size", Slider::BellySize),
    ("belly_height", Slider::BellyHeight),
    ("seat_size", Slider::SeatSize),
    ("seat_width", Slider::SeatWidth),
    ("seat_projection", Slider::SeatProjection),
    ("upper_back", Slider::UpperBack),
    ("arm_muscle", Slider::ArmMuscle),
    ("arm_fat", Slider::ArmFat),
    ("leg_muscle", Slider::LegMuscle),
    ("leg_fat", Slider::LegFat),
    ("muscle_quality", Slider::MuscleQuality),
];

pub(crate) fn dimension_named(name: &str) -> Option<Dimension> {
    Some(match name {
        "length" => Dimension::Length,
        "width" => Dimension::Width,
        "depth" => Dimension::Depth,
        "spread" => Dimension::Spread,
        "size" => Dimension::Size,
        "muscle" => Dimension::Muscle,
        "fat" => Dimension::Fat,
        _ => return None,
    })
}

/// The role `name` gives, on `side` if the part is mirrored; `None` for an unknown name or a
/// sided role without a side.
pub(crate) fn role_named(name: &str, side: Option<Side>) -> Option<Role> {
    Some(match (name, side) {
        ("pelvis", None) => Role::Pelvis,
        ("abdomen", None) => Role::Abdomen,
        ("lower_chest", None) => Role::LowerChest,
        ("upper_chest", None) => Role::UpperChest,
        ("neck", None) => Role::Neck,
        ("head", None) => Role::Head,
        ("collarbone", Some(side)) => Role::Collarbone(side),
        ("upper_arm", Some(side)) => Role::UpperArm(side),
        ("forearm", Some(side)) => Role::Forearm(side),
        ("hand", Some(side)) => Role::Hand(side),
        ("thigh", Some(side)) => Role::Thigh(side),
        ("shin", Some(side)) => Role::Shin(side),
        ("foot", Some(side)) => Role::Foot(side),
        ("toes", Some(side)) => Role::Toes(side),
        _ => return None,
    })
}

/// The element kind `name` gives, on `side` if it has one.
pub(crate) fn kind_named(name: &str, side: Option<Side>) -> Option<ElementKind> {
    Some(match (name, side) {
        ("upper_back", None) => ElementKind::UpperBack,
        ("belly", None) => ElementKind::Belly,
        ("chest", Some(side)) => ElementKind::Chest(side),
        ("seat", Some(side)) => ElementKind::Seat(side),
        ("shoulder", Some(side)) => ElementKind::Shoulder(side),
        ("upper_arm", Some(side)) => ElementKind::UpperArm(side),
        ("forearm", Some(side)) => ElementKind::Forearm(side),
        ("thigh_front", Some(side)) => ElementKind::ThighFront(side),
        ("thigh_back", Some(side)) => ElementKind::ThighBack(side),
        ("calf", Some(side)) => ElementKind::Calf(side),
        _ => return None,
    })
}
