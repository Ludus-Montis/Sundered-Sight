//! Spec 0184 R21: nothing passes through (`specs/0184-a-body.md`, 4.2, want 8; points 5 and
//! 11; Decision 0184-12).
//!
//! Written before the implementation, on the small made-up biped in `support`, moved by the
//! harness in `support::gait`. Through every gait, the crouch and the tuck, no two shapes
//! overlap (neighbours' cores excepted); everything above the legs stays inside the capsule,
//! and the whole body does standing, crouched and tucked (point 5, owner's choice A).
#![allow(
    clippy::expect_used,
    clippy::too_many_lines,
    reason = "test helpers fail the test on invalid fixtures; ticks index short runs"
)]

mod support;

use anatomy::{Role, Side, Slider};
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

/// The parts that aren't a leg's: the trunk, the head and the arms.
fn above_the_legs(body: &anatomy::Body) -> Vec<form::PartId> {
    let legs: Vec<_> = [Side::Left, Side::Right]
        .into_iter()
        .flat_map(|side| [Role::Thigh(side), Role::Shin(side), Role::Foot(side)])
        .filter_map(|role| body.part(role))
        .collect();
    (0..body.shape().parts().len())
        .map(form::PartId::new)
        .filter(|part| !legs.contains(part))
        .collect()
}

fn inside(body: &anatomy::Body, how: &str, extent: anatomy::Extent) {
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

// Point 5 (owner, 2027-01-01, choice A): the legs may stride out of the capsule until 4.3's
// parts collide for themselves; everything above them stays in it, and the whole body does
// standing, crouched and tucked.
#[test]
fn every_pose_stays_in_the_capsule() {
    let body = body();
    let upper = above_the_legs(&body);
    let mut ways = every_way(&body);
    ways.push(("standing", run(&body, &Flat, 30, |_| Input::default())));
    for (how, ticks) in ways {
        let whole = matches!(how, "standing" | "crouching" | "tucked");
        for tick in &ticks {
            let extent = if whole {
                body.extent(&tick.pose)
            } else {
                body.extent_of(&tick.pose, &upper)
            };
            inside(&body, how, extent.expect("the pose fits its body"));
        }
    }
}
