//! Contiguity (spec 0130, 3b.3b settled points 2 and 8): the surface joined to a felt patch,
//! looking the same and within reach of it.

use std::collections::BTreeSet;

use form::Feature;
use quantities::spatial::{WorldDistance, WorldPosition};

use crate::surfaces::{Step, Surfaces, position};

/// How far from a felt patch its stretch reaches.
pub(crate) const REACH: WorldDistance = WorldDistance::from_centimetres(200);

/// The surface samples joined to `start` through face neighbours that are solid and look as
/// `look` does, within [`REACH`] of `felt`: solid samples with open air beside them.
///
/// Cost: O(s log s) in the s solid samples within reach, a couple of thousand at 0.25 m, each
/// read once and its six neighbours looked at; it runs once per new patch, never per tick.
/// Allocates the set walked and the set kept.
pub(crate) fn trace(
    surfaces: &Surfaces<'_>,
    start: Step,
    look: &[Feature],
    felt: WorldPosition,
) -> BTreeSet<Step> {
    let joined = |step: Step| {
        let near = position(step).is_some_and(|at| at.distance_to(felt) <= REACH);
        near && surfaces
            .sample(step)
            .is_some_and(|(sample, made)| sample.distance.is_solid() && made == look)
    };
    let (mut seen, mut kept) = (BTreeSet::from([start]), BTreeSet::new());
    let mut waiting = vec![start];
    while let Some(step) = waiting.pop() {
        if !joined(step) {
            continue;
        }
        if neighbours(step).any(|next| is_open(surfaces, next)) {
            kept.insert(step);
        }
        for next in neighbours(step) {
            if seen.insert(next) {
                waiting.push(next);
            }
        }
    }
    kept
}

/// Whether the sample at `step` is believed open air.
fn is_open(surfaces: &Surfaces<'_>, step: Step) -> bool {
    surfaces
        .sample(step)
        .is_some_and(|(sample, _)| !sample.distance.is_solid())
}

/// The six samples sharing a face with `step`.
fn neighbours([x, y, z]: Step) -> impl Iterator<Item = Step> {
    [
        [x - 1, y, z],
        [x + 1, y, z],
        [x, y - 1, z],
        [x, y + 1, z],
        [x, y, z - 1],
        [x, y, z + 1],
    ]
    .into_iter()
}
