//! Spec 0184 R19, over steps (`specs/0184-a-body.md`, 4.2 point 9): the owner's playtest of
//! the figure found toes planted inside a step's riser.
//!
//! Written before the fix, on the small made-up biped in `support`, moved by the harness in
//! `support::gait`: a planted foot stands on the highest ground under it, heel to toe. How a
//! swinging foot clears a step, and how soon the pelvis is back after one, are tested on the
//! biped from content in `game-sim/tests/body.rs`: this one's knee, held by its calf and
//! hamstring to 60°, can't fold enough to lift a foot onto a step at all.
#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test helpers fail the test on invalid fixtures; ticks index short runs"
)]

mod support;

use anatomy::{Role, Side};
use support::{
    FOOT_LENGTH, HEIGHT, assert_close, body,
    gait::{Flat, Input, Step, joint, run, side_index},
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
                    let (heel, toe) = (spot.y.metres(), spot.y.metres() + FOOT_LENGTH * HEIGHT);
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
