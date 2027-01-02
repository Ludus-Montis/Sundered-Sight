use form::PartId;

use super::{bend_for, heights, reach};
use crate::{
    rig::Leg,
    vector::{about, add, length, less, turned},
};

fn leg() -> Leg {
    Leg {
        thigh: PartId::new(1),
        shin: PartId::new(2),
        foot: PartId::new(3),
        hip: [0.1, 0.0, 0.0],
        knee: [0.0, 0.0, -0.45],
        ankle: [0.0, 0.0, -0.44],
        axis: [-1.0, 0.0, 0.0],
        hip_axis: [1.0, 0.0, 0.0],
        bend: (0.0, 2.0),
        hip_bend: (-0.3, 1.5),
        stance: [0.1, 0.0],
        ankle_height: 0.05,
        toe: [0.0, 0.15],
    }
}

#[test]
fn the_knee_bends_to_make_the_distance() {
    let leg = leg();
    for distance in [0.89, 0.8, 0.6] {
        let bend = bend_for(&leg, distance);
        assert!((leg.span(bend) - distance).abs() < 1e-12);
    }
    assert!(
        bend_for(&leg, 0.95).abs() < 1e-12,
        "straight past its reach"
    );
    assert!(
        (bend_for(&leg, 0.0) - 2.0).abs() < 1e-12,
        "no more than its range"
    );
}

#[test]
fn the_solve_puts_the_ankle_on_its_spot_with_the_knee_forward() {
    let leg = leg();
    let hip = [0.1, 0.0, 0.85];
    for ankle in [[0.1, 0.2, 0.05], [0.3, -0.1, 0.1], [0.0, 0.0, 0.2]] {
        let (thigh, bend) = reach(&leg, hip, ankle, ([0.0, 1.0, 0.0], 1.0));
        let shin = about(leg.axis, bend).then(thigh);
        let knee = add(hip, turned(thigh, leg.knee));
        let placed = add(knee, turned(shin, leg.ankle));
        assert!(
            length(less(placed, ankle)) < 1e-9,
            "{placed:?} for {ankle:?}"
        );
        let [_, north, _] = less(knee, hip);
        assert!(north >= -1e-9, "the knee points forward: {north}");
    }
}

#[test]
fn a_hip_across_from_its_ankle_rises_less() {
    let (low, high) = heights(0.3, 0.5, 0.9);
    assert!((low - 0.4).abs() < 1e-12);
    assert!((high - 0.72_f64.sqrt()).abs() < 1e-12);
}
