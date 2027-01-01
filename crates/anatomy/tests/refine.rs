//! Spec 0184 R20: the whole-body refinement (`specs/0184-a-body.md`, 4.2 point 3; Decision
//! 0184-11).
//!
//! Written before the implementation, on the small made-up biped in `support`, moved by the
//! harness in `support::gait`. Each tick the refinement starts from the exact pose and runs a
//! fixed number of rounds towards balance, with planted feet and every joint's range as hard
//! bounds. It can be turned off per body, and is on by default.
#![allow(
    clippy::expect_used,
    clippy::cast_precision_loss,
    reason = "test helpers fail the test on invalid fixtures; tick and foot counts are small"
)]

mod support;

use anatomy::{Body, Role, Side};
use support::{
    body,
    gait::{Flat, Input, Tick, joint, run, run_with, side_index},
};

const FEET: [Side; 2] = [Side::Left, Side::Right];

fn speeding_up(index: usize) -> Input {
    Input {
        velocity: (0.0, (2.0 * index as f64 / 30.0).min(1.4), 0.0),
        ..Input::default()
    }
}

fn walking(body: &Body) -> impl FnMut(usize) -> Input {
    let speed = body.walking_speed().metres_per_second();
    move |_| Input {
        velocity: (0.0, speed, 0.0),
        ..Input::default()
    }
}

// R20: the refinement is on by default, can be turned off, and changes nothing that is
// already balanced.

#[test]
fn the_refinement_is_on_by_default() {
    let body = body();
    let (default, on) = (
        run(&body, &Flat, 60, speeding_up),
        run_with(&body, &Flat, 60, Some(true), speeding_up),
    );
    for (a, b) in default.iter().zip(&on) {
        assert_eq!(a.pose, b.pose);
    }
}

#[test]
fn the_refinement_can_be_turned_off() {
    let body = body();
    let (on, off) = (
        run_with(&body, &Flat, 30, Some(true), speeding_up),
        run_with(&body, &Flat, 30, Some(false), speeding_up),
    );
    assert!(
        on.iter().zip(&off).any(|(a, b)| a.pose != b.pose),
        "speeding up, the refinement moves something"
    );
}

#[test]
fn standing_still_needs_no_refining() {
    let body = body();
    let (on, off) = (
        run_with(&body, &Flat, 60, Some(true), |_| Input::default()),
        run_with(&body, &Flat, 60, Some(false), |_| Input::default()),
    );
    let (on, off) = (on.last().expect("ran"), off.last().expect("ran"));
    let placed = |tick: &Tick| body.shape().place(&tick.pose).expect("fits");
    let (a, b) = (placed(on), placed(off));
    for ((_, one), (_, other)) in a.iter().zip(b.iter()) {
        let apart = one.at.x_metres() - other.at.x_metres();
        let apart = apart.hypot(one.at.y_metres() - other.at.y_metres());
        let apart = apart.hypot(one.at.z_metres() - other.at.z_metres());
        assert!(
            apart < 1e-6 && one.turn.angle_to(other.turn).degrees().abs() < 1e-4,
            "a body balanced at rest is left as the start made it"
        );
    }
}

// R20: planted feet and every joint's range are hard bounds.

#[test]
fn the_refinement_keeps_planted_feet() {
    let body = body();
    let (on, off) = (
        run_with(&body, &Flat, 150, Some(true), walking(&body)),
        run_with(&body, &Flat, 150, Some(false), walking(&body)),
    );
    for (refined, start) in on.iter().zip(&off) {
        assert_eq!(
            refined.planted, start.planted,
            "the gait's plan is the start's"
        );
        for side in FEET {
            if let Some(spot) = refined.planted[side_index(side)] {
                let ankle = joint(&body, refined, Role::Foot(side));
                assert!(
                    ankle.distance_to(spot).metres() <= 1e-9,
                    "a planted foot stays exactly where the start put it"
                );
            }
        }
    }
}

#[test]
fn the_refinement_keeps_every_joint_in_range() {
    let body = body();
    for tick in run_with(&body, &Flat, 150, Some(true), walking(&body))
        .iter()
        .chain(&run_with(&body, &Flat, 60, Some(true), speeding_up))
    {
        assert_eq!(
            body.out_of_range(&tick.pose).expect("the pose fits"),
            Vec::new(),
            "every joint within its range"
        );
    }
}

// R20: speeding up, the refined pose is nearer its balance than the start's.

/// How far the point that balance needs (the centre of mass carried down along gravity and
/// the acceleration) lies from the middle of the planted feet, in metres.
fn imbalance(body: &Body, tick: &Tick) -> f64 {
    let centre = body.centre_of_mass(&tick.pose).expect("the pose fits");
    let (a, g) = (tick.moving.acceleration, 9.81);
    let (x, y) = (
        centre.x_metres() - centre.z_metres() * a.x() / g,
        centre.y_metres() - centre.z_metres() * a.y() / g,
    );
    let planted: Vec<_> = tick.planted.iter().flatten().collect();
    let count = planted.len() as f64;
    let (px, py) = planted.iter().fold((0.0, 0.0), |(sx, sy), spot| {
        let offset = tick.moving.at.displacement_to(**spot);
        (
            sx + offset.x_metres() / count,
            sy + offset.y_metres() / count,
        )
    });
    (x - px).hypot(y - py)
}

#[test]
fn the_refinement_balances_better() {
    let body = body();
    let (on, off) = (
        run_with(&body, &Flat, 20, Some(true), speeding_up),
        run_with(&body, &Flat, 20, Some(false), speeding_up),
    );
    let total = |ticks: &[Tick]| ticks.iter().map(|tick| imbalance(&body, tick)).sum::<f64>();
    assert!(
        total(&on) < total(&off),
        "refined {} against the start's {}",
        total(&on),
        total(&off)
    );
}

// R20: the same input gives the same pose.

#[test]
fn the_same_input_gives_the_same_pose() {
    let body = body();
    let (once, again) = (
        run(&body, &Flat, 150, walking(&body)),
        run(&body, &Flat, 150, walking(&body)),
    );
    for (a, b) in once.iter().zip(&again) {
        assert_eq!(a.pose, b.pose);
        assert_eq!(a.planted, b.planted);
    }
}
