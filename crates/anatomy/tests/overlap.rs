//! Spec 0184 R21: nothing passes through (`specs/0184-a-body.md`, 4.2, want 8; points 5 and
//! 11; Decision 0184-12).
//!
//! Written before the implementation, on the small made-up biped in `support`, moved by the
//! harness in `support::gait`. Through every gait, the crouch and the tuck, no two shapes
//! overlap (neighbours' cores excepted), and every pose stays inside the capsule.
#![allow(
    clippy::expect_used,
    clippy::too_many_lines,
    reason = "test helpers fail the test on invalid fixtures; ticks index short runs"
)]

mod support;

use anatomy::Slider;
use support::{
    body, body_with,
    gait::{Flat, Input, Tick, run},
};

fn every_way(body: &anatomy::Body) -> Vec<(&'static str, Vec<Tick>)> {
    let (walk, sprint) = (
        body.walking_speed().metres_per_second(),
        body.running_speed().metres_per_second(),
    );
    let moving = |velocity, running| {
        move |_| Input {
            velocity,
            running,
            ..Input::default()
        }
    };
    vec![
        (
            "walking",
            run(body, &Flat, 90, moving((0.0, walk, 0.0), false)),
        ),
        (
            "running",
            run(body, &Flat, 90, moving((0.0, sprint, 0.0), true)),
        ),
        (
            "strafing east",
            run(body, &Flat, 90, moving((0.7 * walk, 0.0, 0.0), false)),
        ),
        (
            "strafing west",
            run(body, &Flat, 90, moving((-0.7 * walk, 0.0, 0.0), false)),
        ),
        (
            "backing up",
            run(body, &Flat, 90, moving((0.0, -0.5 * walk, 0.0), false)),
        ),
        (
            "crouching",
            run(body, &Flat, 30, |_| Input {
                charge: Some(1.0),
                ..Input::default()
            }),
        ),
        (
            "tucked",
            run(body, &Flat, 30, |_| Input {
                rising: Some(1.0),
                airborne: true,
                ..Input::default()
            }),
        ),
    ]
}

#[test]
fn nothing_overlaps_in_any_gait() {
    for body in [
        body(),
        body_with(&[(Slider::LegMuscle, 2.0), (Slider::LegFat, 3.0)]),
    ] {
        for (how, ticks) in every_way(&body) {
            for tick in &ticks {
                let touching = body.overlaps(&tick.pose).expect("the pose fits its body");
                assert!(touching.is_empty(), "{how}: {touching:?} overlap");
            }
        }
    }
}

#[test]
fn every_pose_stays_in_the_capsule() {
    let body = body();
    for (how, ticks) in every_way(&body) {
        for tick in &ticks {
            let Ok(extent) = body.extent(&tick.pose) else {
                panic!("{how}: the pose fits its body");
            };
            assert!(
                extent.radius.metres() <= body.capsule_radius().metres() + 1e-9,
                "{how}: reaches {} past the capsule's {}",
                extent.radius.metres(),
                body.capsule_radius().metres()
            );
            assert!(
                extent.highest.z_metres() <= body.height().metres() + 1e-9,
                "{how}: above its height"
            );
        }
    }
}
