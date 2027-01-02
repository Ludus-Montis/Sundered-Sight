//! Shapes as sets of balls (spec 0184, 4.2; Decision 0184-12): a placed core or element
//! approximated by balls along it, so overlaps and extents share one rule. A cone's balls run
//! its axis, a box's fill it, an ellipsoid's run its longest axis, each within the shape.

use form::{BodyPart, Element, Placement, Shape};
use quantities::spatial::WorldDisplacement;

/// A ball, in metres from the body's feet, in the world's axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ball {
    pub(crate) centre: [f64; 3],
    pub(crate) radius: f64,
}

/// How many balls a run of shape takes at most, either way of its middle: a shape longer than
/// this many radii is covered more coarsely.
const MOST: u32 = 12;

/// The balls of `part`'s core, placed at `placement`.
pub(crate) fn core_balls(part: &BodyPart, placement: Placement) -> Vec<Ball> {
    let along = [part.along.x(), part.along.y(), part.along.z()];
    match part.core {
        Shape::RoundCone {
            length,
            start_radius,
            end_radius,
        } => {
            let (length, near, far) = (length.metres(), start_radius.metres(), end_radius.metres());
            let first = near.min(length / 2.0);
            let last = (length - far).max(first);
            run(placement, along, first, last, near, far)
        }
        Shape::RoundBox {
            half_extents,
            rounding: _,
        } => {
            let half = half_extents.map(quantities::spatial::WorldDistance::metres);
            let centre = core_tip(part).map(|tip| tip / 2.0);
            filled(placement, centre, half)
        }
        Shape::Ellipsoid { radii } => ellipsoid(
            placement,
            [0.0; 3],
            radii.map(quantities::spatial::WorldDistance::metres),
        ),
    }
}

/// Where `part`'s core ends, from its joint in its own frame: as far along the part as its
/// core runs.
pub(crate) fn core_tip(part: &BodyPart) -> [f64; 3] {
    let along = [part.along.x(), part.along.y(), part.along.z()];
    along.map(|a| a * core_length(part))
}

/// How far `part`'s core runs from its joint along the part: a cone's length, a box's size
/// along the way it runs; an ellipsoid sits about the joint.
pub(crate) fn core_length(part: &BodyPart) -> f64 {
    let along = [part.along.x(), part.along.y(), part.along.z()];
    match part.core {
        Shape::RoundCone { length, .. } => length.metres(),
        Shape::RoundBox { half_extents, .. } => along
            .iter()
            .zip(half_extents)
            .map(|(a, h)| 2.0 * a.abs() * h.metres())
            .sum(),
        Shape::Ellipsoid { .. } => 0.0,
    }
}

/// The balls of `element`, on a part placed at `placement`. Every element a plan builds is an
/// ellipsoid (`assemble`), the only shape a body's surface elements take; any other shape would
/// have no balls, so it would neither overlap nor reach, and none is ever built.
pub(crate) fn element_balls(element: &Element, placement: Placement) -> Vec<Ball> {
    let at = [
        element.at.x_metres(),
        element.at.y_metres(),
        element.at.z_metres(),
    ];
    let Shape::Ellipsoid { radii } = element.shape else {
        return Vec::new();
    };
    let turned = Placement {
        at: placement.at,
        turn: element.turn.then(placement.turn),
    };
    let centre = element.turn.inverse().apply(displacement(at));
    ellipsoid(
        turned,
        [centre.x_metres(), centre.y_metres(), centre.z_metres()],
        radii.map(quantities::spatial::WorldDistance::metres),
    )
}

/// Balls along `along` from `first` to `last` metres from the joint, their radii running from
/// `near` to `far`.
fn run(
    placement: Placement,
    along: [f64; 3],
    first: f64,
    last: f64,
    near: f64,
    far: f64,
) -> Vec<Ball> {
    let smallest = near.min(far).max(1e-6);
    let count = steps(last - first, smallest);
    (0..=count)
        .map(|step| {
            let share = share_of(step, count);
            let at = first + (last - first) * share;
            Ball {
                centre: placed(placement, along.map(|a| a * at)),
                radius: near + (far - near) * share,
            }
        })
        .collect()
}

/// Balls filling a box of `half` extents about `centre`, each as wide as its thinnest side.
fn filled(placement: Placement, centre: [f64; 3], half: [f64; 3]) -> Vec<Ball> {
    let radius = half.iter().copied().fold(f64::MAX, f64::min).max(0.0);
    let [cx, cy, cz] = centre;
    let [hx, hy, hz] = half;
    let axis = |h: f64| {
        let count = steps(2.0 * (h - radius), radius.max(1e-6));
        (0..=count).map(move |step| -(h - radius) + 2.0 * (h - radius) * share_of(step, count))
    };
    let mut balls = Vec::new();
    for x in axis(hx) {
        for y in axis(hy) {
            for z in axis(hz) {
                balls.push(Ball {
                    centre: placed(placement, [cx + x, cy + y, cz + z]),
                    radius,
                });
            }
        }
    }
    balls
}

/// Balls along an ellipsoid's longest axis, each as wide as the ellipsoid is there across its
/// narrower radius: within it everywhere.
fn ellipsoid(placement: Placement, centre: [f64; 3], radii: [f64; 3]) -> Vec<Ball> {
    let longest = (0..3).fold(0, |best, axis| {
        if pick(radii, axis) > pick(radii, best) {
            axis
        } else {
            best
        }
    });
    let long = pick(radii, longest);
    let narrow = (0..3)
        .filter(|&axis| axis != longest)
        .map(|axis| pick(radii, axis))
        .fold(f64::MAX, f64::min);
    if long <= 0.0 || narrow <= 0.0 {
        return Vec::new();
    }
    let reach = long - narrow;
    let count = steps(2.0 * reach, narrow);
    (0..=count)
        .map(|step| {
            let t = -reach + 2.0 * reach * share_of(step, count);
            let mut at = centre;
            if let Some(part) = at.get_mut(longest) {
                *part += t;
            }
            let across = (1.0 - (t / long) * (t / long)).max(0.0).sqrt();
            Ball {
                centre: placed(placement, at),
                radius: narrow * across.max(narrow / long),
            }
        })
        .collect()
}

/// How many steps cover `span` at half a `radius` each, at most `MOST` either way.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the count is held between 0 and 2 × MOST before it is cast"
)]
fn steps(span: f64, radius: f64) -> usize {
    let wanted = (span / (radius / 2.0)).ceil();
    if wanted.is_finite() && wanted > 0.0 {
        (wanted.min(2.0 * f64::from(MOST))) as usize
    } else {
        0
    }
}

#[expect(clippy::cast_precision_loss, reason = "counts are a few dozen")]
fn share_of(step: usize, count: usize) -> f64 {
    if count == 0 {
        0.5
    } else {
        step as f64 / count as f64
    }
}

fn pick(values: [f64; 3], axis: usize) -> f64 {
    values.get(axis).copied().unwrap_or(0.0)
}

fn displacement([x, y, z]: [f64; 3]) -> WorldDisplacement {
    WorldDisplacement::from_metres(x, y, z).unwrap_or(WorldDisplacement::ZERO)
}

/// `local`, in a part's frame, where the part is placed.
fn placed(placement: Placement, local: [f64; 3]) -> [f64; 3] {
    let turned = placement.turn.apply(displacement(local));
    [
        placement.at.x_metres() + turned.x_metres(),
        placement.at.y_metres() + turned.y_metres(),
        placement.at.z_metres() + turned.z_metres(),
    ]
}

/// Whether `a` and `b` overlap by more than `tolerance` metres. Their counts multiplied, each
/// held to at most `2 × MOST + 1` along an axis, so a pair costs a few hundred distances.
pub(crate) fn overlap(a: &[Ball], b: &[Ball], tolerance: f64) -> bool {
    a.iter().any(|one| {
        b.iter().any(|other| {
            let [dx, dy, dz] = [0, 1, 2].map(|i| pick(one.centre, i) - pick(other.centre, i));
            let reach = one.radius + other.radius - tolerance;
            reach > 0.0 && dx * dx + dy * dy + dz * dz < reach * reach
        })
    })
}
