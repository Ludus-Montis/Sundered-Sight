//! A leg by a closed-form two-joint solve (Decision 0184-11 point 2): the knee bent to make the
//! hip to ankle distance, the thigh turned to point it at the ankle, the knee towards the
//! facing. And the pelvis heights at which a foot stays within the leg's reach.

use quantities::spatial::Rotation;

use crate::{
    rig::Leg,
    vector::{Vector, about, add, between, cross, dot, length, less, scaled, turned, unit},
};

/// The knee's bend, in radians within its range, that puts the ankle `distance` from the hip.
pub(crate) fn bend_for(leg: &Leg, distance: f64) -> f64 {
    // |knee + R(k)·ankle|² = C + 2(α cos k + β sin k), the ankle split along the axis and across.
    let Some(axis) = unit(leg.axis) else {
        return leg.bend.0;
    };
    let along = scaled(axis, dot(leg.ankle, axis));
    let across = less(leg.ankle, along);
    let (alpha, beta) = (dot(leg.knee, across), dot(leg.knee, cross(axis, across)));
    let rho = alpha.hypot(beta);
    if rho < 1e-12 {
        return leg.bend.0;
    }
    let constant = dot(leg.knee, leg.knee) + dot(leg.ankle, leg.ankle) + 2.0 * dot(leg.knee, along);
    let cosine = ((distance * distance - constant) / (2.0 * rho)).clamp(-1.0, 1.0);
    let bend = libm::atan2(beta, alpha) + libm::acos(cosine);
    bend.max(leg.bend.0).min(leg.bend.1)
}

/// The thigh's turn in the world and the knee's bend that put the ankle at `ankle` from a hip
/// at `hip`, the knee bending towards `forward`, reaching no further than `longest`. Exact
/// while the ankle is within the leg's range; past it, the ankle is as near as the knee
/// allows, on the line from the hip.
pub(crate) fn reach(
    leg: &Leg,
    hip: Vector,
    ankle: Vector,
    (forward, longest): (Vector, f64),
) -> (Rotation, f64) {
    let to = less(ankle, hip);
    let bend = bend_for(leg, length(to).min(longest));
    let shin = add(leg.knee, turned(about(leg.axis, bend), leg.ankle));
    let way = unit(to).unwrap_or([0.0, 0.0, -1.0]);
    let knee_axis = unit(cross(forward, way)).unwrap_or(leg.axis);
    let first = between(leg.axis, knee_axis);
    let thigh = first.then(between(turned(first, shin), way));
    (thigh, bend)
}

/// The least and most heights of a hip above `ankle` that keep the leg within
/// `shortest..=longest` of it, the hip `across` from the ankle horizontally.
pub(crate) fn heights(across: f64, shortest: f64, longest: f64) -> (f64, f64) {
    let rise = |span: f64| (span * span - across * across).max(0.0).sqrt();
    (rise(shortest), rise(longest))
}

#[cfg(test)]
#[path = "legs.tests.rs"]
mod tests;
