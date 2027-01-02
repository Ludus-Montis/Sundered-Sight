//! Spec 0184 R19, over steps (`specs/0184-a-body.md`, 4.2 point 9): the owner's playtest of
//! the figure found a swinging foot cutting through a step's edge, toes planted inside a
//! step's riser, and the body sinking into a step for a second after stepping up.
//!
//! Written before the fix, on the small made-up biped in `support`, moved by the harness in
//! `support::gait`. A swinging foot clears the ground under it; a planted foot stands on the
//! highest ground under it, heel to toe; after a step up the pelvis is soon back at its
//! height.
#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_precision_loss,
    reason = "test helpers fail the test on invalid fixtures; ticks index short runs"
)]

mod support;

use anatomy::{Role, Side};
use support::{
    FOOT_LENGTH, assert_close, body,
    gait::{Flat, Input, Step, Tick, joint, run, side_index},
};

const FEET: [Side; 2] = [Side::Left, Side::Right];

fn walking_north(speed: f64) -> impl FnMut(usize) -> Input {
    move |_| Input {
        velocity: (0.0, speed, 0.0),
        ..Input::default()
    }
}

fn ankle_height(body: &anatomy::Body) -> f64 {
    let standing = run(body, &Flat, 1, |_| Input::default());
    joint(body, &standing[0], Role::Foot(Side::Left)).z.metres()
}

/// The height of `step`'s ground at `north`.
fn ground(step: &Step, north: f64) -> f64 {
    if north >= step.from_y { step.rise } else { 0.0 }
}

/// How high the pelvis stands above the capsule's feet.
fn pelvis_height(body: &anatomy::Body, tick: &Tick) -> f64 {
    joint(body, tick, Role::Pelvis).z.metres() - tick.moving.at.z.metres()
}

// R19: a swinging foot clears the ground under it, up a step or down.

#[test]
fn a_swinging_foot_clears_the_ground_under_it() {
    let body = body();
    let (lifted, walking) = (
        ankle_height(&body),
        body.walking_speed().metres_per_second(),
    );
    for rise in [0.4, 0.2, -0.3] {
        for from_y in [0.9, 1.0, 1.1, 1.2] {
            let step = Step { from_y, rise };
            for tick in run(&body, &step, 90, walking_north(walking)) {
                for side in FEET {
                    if tick.planted[side_index(side)].is_none() {
                        let at = joint(&body, &tick, Role::Foot(side));
                        let under = ground(&step, at.y.metres()) + lifted;
                        assert!(
                            at.z.metres() >= under - 1e-6,
                            "a swinging ankle at {:.3} m stays above the ground under it, \
                             {under:.3} m, on a {rise} m step at {from_y} m",
                            at.z.metres()
                        );
                    }
                }
            }
        }
    }
}

// R19: a planted foot stands on the highest ground under it, heel to toe.

#[test]
fn a_planted_foot_stands_on_the_highest_ground_under_it() {
    let body = body();
    let (lifted, walking) = (
        ankle_height(&body),
        body.walking_speed().metres_per_second(),
    );
    let mut up = 0;
    for from_y in [0.9, 0.95, 1.0, 1.05, 1.1, 1.15, 1.2] {
        let step = Step { from_y, rise: 0.4 };
        for tick in run(&body, &step, 120, walking_north(walking)) {
            for side in FEET {
                if let Some(spot) = tick.planted[side_index(side)] {
                    let (heel, toe) = (spot.y.metres(), spot.y.metres() + FOOT_LENGTH);
                    let highest = ground(&step, heel).max(ground(&step, toe));
                    assert_close(spot.z.metres() - highest, lifted, 1e-6);
                    if highest > 0.0 {
                        up += 1;
                    }
                }
            }
        }
    }
    assert!(up > 0, "it walked up onto the step");
}

// R19: after a step up, the pelvis is soon back at its height.

/// The lowest the pelvis stands walking on level ground, once under way.
fn walking_height(body: &anatomy::Body, speed: f64) -> f64 {
    run(body, &Flat, 120, walking_north(speed))[60..]
        .iter()
        .map(|tick| pelvis_height(body, tick))
        .fold(f64::MAX, f64::min)
}

#[test]
fn after_a_step_up_the_pelvis_is_soon_back_at_its_height() {
    let body = body();
    let walking = body.walking_speed().metres_per_second();
    let level = walking_height(&body, walking);
    let step = Step {
        from_y: 1.0,
        rise: 0.4,
    };
    let ticks = run(&body, &step, 120, walking_north(walking));
    let last_below = ticks
        .iter()
        .rposition(|tick| {
            tick.planted
                .iter()
                .flatten()
                .any(|spot| spot.z.metres() < step.rise / 2.0)
        })
        .expect("it started below the step");
    let settled = last_below + 9;
    assert!(settled < ticks.len(), "it walked on for 0.3 s on the step");
    for (index, tick) in ticks.iter().enumerate().skip(settled) {
        let height = pelvis_height(&body, tick);
        assert!(
            height >= level - 0.01,
            "0.3 s after its last foot left the lower ground, the pelvis stands {height:.3} m \
             above the capsule, against {level:.3} m walking on the level (tick {index})"
        );
    }
}
