//! Where a body's mass is (Decision 0184-11 point 3): each part's core at its middle and each
//! element where it sits, and their centre in a pose, which the refinement balances.

use quantities::spatial::Rotation;

use crate::{
    rig::Rig,
    sizing::SizedPart,
    vector::{Vector, add, scaled, turned},
};

/// A part's masses in its own frame: its core's at its middle, then each element's.
pub(crate) type Points = Vec<(f64, Vector)>;

/// Each part's masses, in kilograms and metres from its joint.
pub(crate) fn points(parts: &[SizedPart]) -> Vec<Points> {
    parts
        .iter()
        .map(|part| {
            let core = (part.mass, scaled(part.along, part.length / 2.0));
            std::iter::once(core)
                .chain(
                    part.elements
                        .iter()
                        .map(|element| (element.mass, element.at)),
                )
                .collect()
        })
        .collect()
}

/// The centre of the masses `points`, each part placed at its joint and turned as `placed`
/// gives, part by part. Linear in the parts and their elements.
pub(crate) fn centre(
    points: &[Points],
    placed: impl Iterator<Item = (Vector, Rotation)>,
) -> Vector {
    let (mut sum, mut mass) = ([0.0; 3], 0.0);
    for (masses, (at, turn)) in points.iter().zip(placed) {
        for &(kilograms, local) in masses {
            sum = add(sum, scaled(add(at, turned(turn, local)), kilograms));
            mass += kilograms;
        }
    }
    if mass > 0.0 {
        scaled(sum, 1.0 / mass)
    } else {
        sum
    }
}

/// Each part's joint in the pose's frame into `at`, the root's at `root` and every part turned
/// in the world as `world` says. Linear in the parts; reuses `at`.
pub(crate) fn positions(rig: &Rig, world: &[Rotation], root: Vector, at: &mut Vec<Vector>) {
    at.clear();
    for (index, joint) in rig.joints.iter().enumerate() {
        let parent = rig.parents.get(index).copied().flatten();
        let placed = parent
            .and_then(|parent| Some((*at.get(parent)?, *world.get(parent)?)))
            .map_or(root, |(from, turn)| add(from, turned(turn, *joint)));
        at.push(placed);
    }
}
