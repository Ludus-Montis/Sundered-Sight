//! Sized parts as a body's shape (spec 0184, 4.2): cores from their kinds and dimensions,
//! elements as ellipsoids, the eyes on the head, and the rest pose, standing on the soles.

use form::{BodyPart, BodyShape, Element, PartId, Placement, Pose, Shape};
use quantities::spatial::{Direction, Rotation, WorldDisplacement, WorldDistance};

use crate::{
    CoreKind, Role,
    sizing::{SizedPart, unit},
    tuning::{EYES_FORWARD, EYES_UP, ROUNDING, TAPER},
};

fn metres(value: f64) -> WorldDistance {
    WorldDistance::from_metres(value.max(0.0)).unwrap_or(WorldDistance::ZERO)
}

fn offset([x, y, z]: [f64; 3]) -> WorldDisplacement {
    WorldDisplacement::from_metres(x, y, z).unwrap_or(WorldDisplacement::ZERO)
}

fn direction([x, y, z]: [f64; 3]) -> Option<Direction> {
    Direction::from_components(x, y, z).ok()
}

/// `part`'s core: a cone along it, or a box from its joint along it, its length along the way
/// it runs and its width and depth across.
fn core(part: &SizedPart) -> Shape {
    match part.core {
        CoreKind::RoundCone => Shape::RoundCone {
            length: metres(part.length),
            start_radius: metres(part.width),
            end_radius: metres(part.width * TAPER),
        },
        CoreKind::RoundBox => {
            let [ax, ay, az] = part.along.map(f64::abs);
            let (half, w, d) = (part.length / 2.0, part.width, part.depth);
            let extents = if ax >= ay.max(az) {
                [half, d, w]
            } else if ay >= az {
                [w, half, d]
            } else {
                [w, d, half]
            };
            Shape::RoundBox {
                half_extents: extents.map(metres),
                rounding: metres(w.min(d) * ROUNDING),
            }
        }
    }
}

/// The body's shape from `parts`, its eyes on its head if it has one.
pub(crate) fn shape(parts: &[SizedPart]) -> Option<BodyShape> {
    let built = BodyShape::new(
        parts
            .iter()
            .map(|part| {
                Some(BodyPart {
                    parent: part.parent.map(PartId::new),
                    joint: offset(part.joint),
                    along: direction(part.along)?,
                    core: core(part),
                    elements: part.elements.iter().map(element).collect(),
                })
            })
            .collect::<Option<Vec<_>>>()?,
    )
    .ok()?;
    let Some(head) = parts.iter().position(|part| part.role == Role::Head) else {
        return Some(built);
    };
    let eyes = parts.get(head).map_or([0.0; 3], |part| {
        let [ux, uy, uz] = unit(part.along).map(|a| a * part.length * EYES_UP);
        [ux, uy + part.width * EYES_FORWARD, uz]
    });
    built.seeing_from(PartId::new(head), offset(eyes)).ok()
}

fn element(element: &crate::sizing::SizedElement) -> Element {
    Element {
        at: offset(element.at),
        turn: Rotation::IDENTITY,
        shape: Shape::Ellipsoid {
            radii: element.radii.map(metres),
        },
    }
}

/// Every part at rest, its root `root_height` up: every turn none.
pub(crate) fn rest(parts: usize, root_height: f64) -> Pose {
    Pose::new(
        Placement {
            at: offset([0.0, 0.0, root_height]),
            turn: Rotation::IDENTITY,
        },
        vec![Rotation::IDENTITY; parts.saturating_sub(1)],
    )
}

/// `parts` with every length scaled by `by`.
pub(crate) fn scaled(parts: &[SizedPart], by: f64) -> Vec<SizedPart> {
    parts
        .iter()
        .map(|part| SizedPart {
            joint: part.joint.map(|v| v * by),
            length: part.length * by,
            width: part.width * by,
            depth: part.depth * by,
            elements: part
                .elements
                .iter()
                .map(|element| crate::sizing::SizedElement {
                    at: element.at.map(|v| v * by),
                    radii: element.radii.map(|v| v * by),
                    ..element.clone()
                })
                .collect(),
            ..part.clone()
        })
        .collect()
}
