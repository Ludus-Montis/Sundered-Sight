//! Spec 0184 R19: the exact start of the intended pose (`specs/0184-a-body.md`, 4.2 points 3,
//! 8 to 11; Decisions 0184-7, 0184-11).
//!
//! Written before the implementation, on the small made-up biped in `support`, moved by the
//! harness in `support::gait`. A body standing still holds still; walking, every foot is
//! planned and a planted foot stays put; the head follows the look, the body leans from its
//! acceleration, a held jump crouches and a rising one tucks.
#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss,
    reason = "test helpers fail the test on invalid fixtures; ticks index short runs"
)]

mod support;

use anatomy::{Role, Side, tuning};
use support::{
    assert_close, body,
    gait::{Flat, Input, Step, Tick, joint, run, run_with, side_index, tilt, turn, yaw},
};

const FEET: [Side; 2] = [Side::Left, Side::Right];

fn walking_north(speed: f64) -> impl FnMut(usize) -> Input {
    move |_| Input {
        velocity: (0.0, speed, 0.0),
        ..Input::default()
    }
}

fn ankle(body: &anatomy::Body, tick: &Tick, side: Side) -> (f64, f64, f64) {
    let at = joint(body, tick, Role::Foot(side));
    (at.x.metres(), at.y.metres(), at.z.metres())
}

fn distance(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2)).sqrt()
}

// R19: standing still holds still, feet flat, hips over them (want 1).

#[test]
fn standing_still_holds_still() {
    let body = body();
    let ticks = run(&body, &Flat, 90, |_| Input::default());
    let settled = &ticks[30..];
    for pair in settled.windows(2) {
        assert_eq!(pair[0].pose, pair[1].pose, "a body at rest doesn't tremble");
    }
    let last = ticks.last().expect("ticks ran");
    assert!(
        last.planted.iter().all(Option::is_some),
        "both feet planted"
    );
    let (left, right) = (
        ankle(&body, last, Side::Left),
        ankle(&body, last, Side::Right),
    );
    let pelvis = joint(&body, last, Role::Pelvis);
    assert_close(pelvis.x.metres(), f64::midpoint(left.0, right.0), 0.01);
    assert_close(pelvis.y.metres(), f64::midpoint(left.1, right.1), 0.01);
    for side in FEET {
        let (pitch, _) = tilt(turn(&body, last, Role::Foot(side)));
        assert_close(pitch, 0.0, 1.0);
    }
}

// R19: walking, a planted foot stays put, and every step is within reach.

#[test]
fn a_planted_foot_stays_put() {
    let body = body();
    let walking = body.walking_speed().metres_per_second();
    let ticks = run(&body, &Flat, 150, walking_north(walking));
    let mut lifts = 0;
    for tick in &ticks {
        for side in FEET {
            if let Some(planted) = tick.planted[side_index(side)] {
                let at = ankle(&body, tick, side);
                let spot = (planted.x.metres(), planted.y.metres(), planted.z.metres());
                assert!(distance(at, spot) <= 1e-9, "a planted foot doesn't slide");
            }
        }
    }
    for pair in ticks.windows(2) {
        for index in 0..2 {
            if pair[0].planted[index].is_some() && pair[1].planted[index].is_none() {
                lifts += 1;
            }
        }
    }
    assert!(
        lifts >= 6,
        "walking five seconds lifts the feet in turn, got {lifts}"
    );
}

#[test]
fn every_step_is_within_reach() {
    let body = body();
    let rest = run(&body, &Flat, 1, |_| Input::default());
    let reach = |tick: &Tick, side| {
        let hip = joint(&body, tick, Role::Thigh(side));
        distance(
            (hip.x.metres(), hip.y.metres(), hip.z.metres()),
            ankle(&body, tick, side),
        )
    };
    let full = reach(&rest[0], Side::Left);
    let running = body.running_speed().metres_per_second();
    for tick in run(&body, &Flat, 150, |_| Input {
        velocity: (0.0, running, 0.0),
        running: true,
        ..Input::default()
    }) {
        for side in FEET {
            assert!(
                reach(&tick, side) <= 0.98 * full + 1e-9,
                "a leg never reaches past 98% of its length"
            );
        }
    }
}

#[test]
fn stopping_closes_the_feet() {
    let body = body();
    let walking = body.walking_speed().metres_per_second();
    let ticks = run(&body, &Flat, 150, |index| {
        let speed = match index {
            0..60 => walking,
            60..70 => walking * (70 - index) as f64 / 10.0,
            _ => 0.0,
        };
        Input {
            velocity: (0.0, speed, 0.0),
            ..Input::default()
        }
    });
    let last = ticks.last().expect("ticks ran");
    assert!(
        last.planted.iter().all(Option::is_some),
        "it ends on both feet"
    );
    let (left, right) = (
        ankle(&body, last, Side::Left),
        ankle(&body, last, Side::Right),
    );
    assert!(
        (left.1 - right.1).abs() < 0.05,
        "the closing step brings the feet side by side"
    );
}

// R19: sideways the feet never cross; backwards the strides are shorter (point 9).

#[test]
fn sideways_the_feet_never_cross() {
    let body = body();
    for east in [1.0, -1.0] {
        for tick in run(&body, &Flat, 120, |_| Input {
            velocity: (east, 0.0, 0.0),
            ..Input::default()
        }) {
            let (left, right) = (
                ankle(&body, &tick, Side::Left),
                ankle(&body, &tick, Side::Right),
            );
            assert!(left.0 < right.0, "the left foot stays left of the right");
        }
    }
}

fn longest_stride(ticks: &[Tick]) -> f64 {
    let mut longest: f64 = 0.0;
    for index in 0..2 {
        let spots: Vec<_> = ticks
            .windows(2)
            .filter_map(
                |pair| match (pair[0].planted[index], pair[1].planted[index]) {
                    (None, Some(spot)) => Some(spot),
                    _ => None,
                },
            )
            .collect();
        for pair in spots.windows(2) {
            longest = longest.max(pair[0].distance_to(pair[1]).metres());
        }
    }
    longest
}

#[test]
fn backwards_strides_are_shorter() {
    let body = body();
    let forwards = run(&body, &Flat, 150, walking_north(1.0));
    let backwards = run(&body, &Flat, 150, walking_north(-1.0));
    assert!(
        longest_stride(&backwards) < longest_stride(&forwards),
        "backwards {} against forwards {}",
        longest_stride(&backwards),
        longest_stride(&forwards)
    );
}

// R19: the head follows the look within the neck, then the upper spine; at its own rate.

fn looking(east_of_north: f64) -> impl FnMut(usize) -> Input {
    let radians = east_of_north.to_radians();
    move |_| Input {
        look: Some((radians.sin(), radians.cos())),
        ..Input::default()
    }
}

#[test]
fn the_head_follows_the_look_within_the_neck() {
    let body = body();
    let near = run(&body, &Flat, 60, looking(20.0));
    let last = near.last().expect("ticks ran");
    assert_close(yaw(turn(&body, last, Role::Head)), 20.0, 1.0);
    assert_close(yaw(turn(&body, last, Role::UpperChest)), 0.0, 1.0);
    let far = run(&body, &Flat, 60, looking(70.0));
    let last = far.last().expect("ticks ran");
    let (head, chest) = (
        yaw(turn(&body, last, Role::Head)),
        yaw(turn(&body, last, Role::UpperChest)),
    );
    assert!(
        chest > 1.0,
        "past the neck, the upper spine turns too: {chest}°"
    );
    assert!(
        head > 30.0 && head <= 70.0 + 1e-6,
        "the head goes as far as it can: {head}°"
    );
}

#[test]
fn the_head_turns_at_its_rate() {
    let body = body();
    let first = run(&body, &Flat, 1, looking(60.0));
    let turned = yaw(turn(&body, &first[0], Role::Head));
    let most = tuning::HEAD_TURN_RATE.turns_per_second() * 360.0 / 30.0;
    assert!(turned > 0.0, "it starts to turn at once");
    assert!(
        turned <= most + 1e-6,
        "no faster than its rate: {turned}° in a tick"
    );
}

// R19: the body leans from the acceleration its legs produce (point 10). The exact start's
// share, so measured with the refinement off: the refinement leans further for balance (R20).

fn lean(acceleration: (f64, f64)) -> impl FnMut(usize) -> Input {
    move |index| {
        let seconds = index as f64 / 30.0;
        Input {
            velocity: (
                acceleration.0 * seconds,
                0.5 + acceleration.1 * seconds,
                0.0,
            ),
            ..Input::default()
        }
    }
}

fn expected_lean(acceleration: f64) -> f64 {
    tuning::LEAN_SHARE * (acceleration / 9.81).atan().to_degrees()
}

#[test]
fn speeding_up_leans_forward() {
    let body = body();
    let ticks = run_with(&body, &Flat, 30, Some(false), lean((0.0, 2.0)));
    let (angle, (east, north)) = tilt(turn(&body, ticks.last().expect("ran"), Role::UpperChest));
    assert_close(angle, expected_lean(2.0), 1.0);
    assert!(north > 0.0 && north > east.abs(), "it leans forward");
}

#[test]
fn a_turn_leans_in() {
    let body = body();
    let ticks = run_with(&body, &Flat, 30, Some(false), lean((2.0, 0.0)));
    let (angle, (east, north)) = tilt(turn(&body, ticks.last().expect("ran"), Role::UpperChest));
    assert_close(angle, expected_lean(2.0), 1.0);
    assert!(
        east > 0.0 && east > north.abs(),
        "it leans towards the turn's centre"
    );
}

#[test]
fn a_steady_walk_doesnt_lean() {
    let body = body();
    for tick in &run(&body, &Flat, 90, walking_north(1.0))[30..] {
        let (angle, _) = tilt(turn(&body, tick, Role::UpperChest));
        assert!(angle <= 1.0, "a steady walk stays upright: {angle}°");
    }
}

// R19: a held jump's crouch deepens with its charge; a rising one tucks (point 11).

fn knee_bend(body: &anatomy::Body, tick: &Tick) -> f64 {
    let (thigh, shin) = (
        turn(body, tick, Role::Thigh(Side::Left)),
        turn(body, tick, Role::Shin(Side::Left)),
    );
    shin.angle_to(thigh).degrees()
}

#[test]
fn the_crouch_deepens_with_the_charge() {
    let body = body();
    let crouched = |charge| {
        let ticks = run(&body, &Flat, 30, |_| Input {
            charge: Some(charge),
            ..Input::default()
        });
        let last = ticks.into_iter().last().expect("ran");
        (
            joint(&body, &last, Role::Pelvis).z.metres(),
            knee_bend(&body, &last),
        )
    };
    let (quarter, half, full) = (crouched(0.25), crouched(0.5), crouched(1.0));
    assert!(
        quarter.0 > half.0 && half.0 > full.0,
        "the hips lower as it charges"
    );
    let deepest = body
        .range_of(body.part(Role::Shin(Side::Left)).expect("a knee"))
        .expect("a range")
        .flex
        .1
        .degrees();
    assert_close(full.1, deepest, 2.0);
}

#[test]
fn the_tuck_lifts_the_feet() {
    let body = body();
    let ticks = run(&body, &Flat, 10, |_| Input {
        rising: Some(1.0),
        airborne: true,
        ..Input::default()
    });
    let last = ticks.last().expect("ran");
    let standing = run(&body, &Flat, 1, |_| Input::default());
    for side in FEET {
        let lifted = ankle(&body, last, side).2 - ankle(&body, &standing[0], side).2;
        assert_close(lifted, body.tuck().metres(), 0.01);
    }
}

// R19: stepping up plants each foot on the ground under it.

#[test]
fn steps_plant_each_foot_on_its_ground() {
    let body = body();
    let (rise, standing) = (0.4, run(&body, &Flat, 1, |_| Input::default()));
    let ankle_height = ankle(&body, &standing[0], Side::Left).2;
    let walking = body.walking_speed().metres_per_second();
    let ticks = run(
        &body,
        &Step { from_y: 1.0, rise },
        120,
        walking_north(walking),
    );
    let mut up = 0;
    for tick in &ticks {
        for side in FEET {
            if let Some(spot) = tick.planted[side_index(side)] {
                let ground = if spot.y.metres() >= 1.0 { rise } else { 0.0 };
                assert_close(spot.z.metres() - ground, ankle_height, 1e-6);
                if ground > 0.0 {
                    up += 1;
                }
            }
        }
    }
    assert!(up > 0, "it walked up onto the step");
}
