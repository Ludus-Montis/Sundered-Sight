//! A plan sized by a build (Decisions 0184-10, 0184-12): each part's and element's
//! dimensions in metres and mass in kilograms. Shape sliders (`Length`, `Width`, `Depth`,
//! `Spread`) change dimensions alone; tissue sliders (`Size`, `Muscle`, `Fat`) change mass and
//! the size that holds it. Masses are re-normalised so they sum to the build's mass.

use crate::{
    Build, BuildError, CoreKind, Dimension, ElementKind, JointLimits, Limited, Plan, PlanElement,
    PlanPart, Role, SliderUse,
};

/// A part, sized: its dimensions at the build's height before the height is made exact.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SizedPart {
    pub(crate) role: Role,
    pub(crate) parent: Option<usize>,
    pub(crate) joint: [f64; 3],
    pub(crate) along: [f64; 3],
    pub(crate) bends_about: [f64; 3],
    pub(crate) core: CoreKind,
    pub(crate) length: f64,
    pub(crate) width: f64,
    pub(crate) depth: f64,
    pub(crate) mass: f64,
    pub(crate) muscle: f64,
    pub(crate) limits: JointLimits,
    pub(crate) limited: Limited,
    pub(crate) elements: Vec<SizedElement>,
}

/// An element, sized.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SizedElement {
    pub(crate) kind: ElementKind,
    pub(crate) at: [f64; 3],
    pub(crate) radii: [f64; 3],
    pub(crate) mass: f64,
    pub(crate) muscle: f64,
}

/// Every slider within its range, or the first that isn't.
pub(crate) fn check_sliders(plan: &Plan, build: &Build) -> Result<(), BuildError> {
    for (&slider, &value) in &build.sliders {
        let (low, high) = plan.ranges.get(&slider).copied().unwrap_or((1.0, 1.0));
        if !(low..=high).contains(&value) {
            return Err(BuildError::OutOfRange {
                slider,
                value,
                low,
                high,
            });
        }
    }
    Ok(())
}

/// How `uses` scale `dimension` under `build`: the product of each use's 1 + w × (v − 1).
fn factor(uses: &[SliderUse], dimension: Dimension, build: &Build) -> f64 {
    uses.iter()
        .filter(|used| used.dimension == dimension)
        .map(|used| 1.0 + used.weight * (build.value(used.slider) - 1.0))
        .product()
}

/// How much its tissue grows: muscle and fat by their sliders, the rest as it was.
fn tissue(uses: &[SliderUse], muscle: f64, fat: f64, build: &Build) -> (f64, f64) {
    let (grown_muscle, grown_fat) = (
        muscle * factor(uses, Dimension::Muscle, build),
        fat * factor(uses, Dimension::Fat, build),
    );
    (
        grown_muscle + grown_fat + (1.0 - muscle - fat),
        grown_muscle,
    )
}

/// Every part and element sized under `build`, their masses summing to its mass. Linear in
/// the parts and elements.
pub(crate) fn sized(plan: &Plan, build: &Build) -> Vec<SizedPart> {
    let height = build.height.metres();
    let mut parts: Vec<SizedPart> = plan
        .parts
        .iter()
        .map(|part| sized_part(plan, part, build, height))
        .collect();
    let total: f64 = parts
        .iter()
        .map(|part| part.mass + part.elements.iter().map(|e| e.mass).sum::<f64>())
        .sum();
    let scale = if total > 0.0 {
        build.mass.kilograms() / total
    } else {
        0.0
    };
    for part in &mut parts {
        part.mass *= scale;
        part.muscle *= scale;
        for element in &mut part.elements {
            element.mass *= scale;
            element.muscle *= scale;
        }
    }
    parts
}

fn sized_part(plan: &Plan, part: &PlanPart, build: &Build, height: f64) -> SizedPart {
    let uses = &part.sliders;
    let size = factor(uses, Dimension::Size, build);
    let (grown, muscle) = tissue(uses, part.muscle, part.fat, build);
    let girth = grown.sqrt() * size;
    let spread = factor(uses, Dimension::Spread, build);
    let [jx, jy, jz] = part.joint;
    SizedPart {
        role: part.role,
        parent: part
            .parent
            .and_then(|parent| plan.parts.iter().position(|p| p.role == parent)),
        joint: [jx * spread * height, jy * height, jz * height],
        along: unit(part.along),
        bends_about: unit(part.bends_about),
        core: part.core,
        length: part.length * factor(uses, Dimension::Length, build) * size * height,
        width: part.width * factor(uses, Dimension::Width, build) * girth * height,
        depth: part.depth * factor(uses, Dimension::Depth, build) * girth * height,
        mass: part.mass * grown * cube(size),
        muscle: part.mass * muscle * cube(size),
        limits: part.limits,
        limited: part.limited,
        elements: part
            .elements
            .iter()
            .map(|element| sized_element(element, build, height))
            .collect(),
    }
}

fn sized_element(element: &PlanElement, build: &Build, height: f64) -> SizedElement {
    let uses = &element.sliders;
    let size = factor(uses, Dimension::Size, build);
    let (grown, muscle) = tissue(uses, element.muscle, element.fat, build);
    let scale = libm::cbrt(grown) * size * height;
    SizedElement {
        kind: element.kind,
        at: element.at.map(|part| part * height),
        radii: element.radii.map(|radius| (radius * scale).max(0.0)),
        mass: element.mass * grown * cube(size),
        muscle: element.mass * muscle * cube(size),
    }
}

/// `v` scaled to length one; content's axes are checked directions (`Plan::new`).
pub(crate) fn unit([x, y, z]: [f64; 3]) -> [f64; 3] {
    let length = (x * x + y * y + z * z).sqrt();
    if length > 0.0 {
        [x / length, y / length, z / length]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// `v` cubed, by multiplication: the same on every platform (Decision 0184-4).
fn cube(v: f64) -> f64 {
    v * v * v
}
