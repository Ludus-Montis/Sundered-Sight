//! Spec 0184 R17: flesh limits the joints (`specs/0184-a-body.md`, 4.2; Decision 0184-12 point
//! 5).
//!
//! Written before the implementation, on the small made-up biped in `support`. Surface elements
//! collide with everything but their own part, so a joint marked as limited by flesh bends only
//! until its flesh meets; neighbouring parts' cores, which meet at their joint, ignore each
//! other. A joint marked as its own limit's bends to its plan's limit.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

mod support;

use anatomy::{Body, ElementKind, Piece, Role, Side, Slider};
use form::PartId;
use quantities::spatial::Angle;
use support::{KNEE_LIMIT, body, body_with, part, parts};

fn degrees(value: f64) -> Angle {
    Angle::from_degrees(value).expect("test value is an angle")
}

fn touching(body: &Body, joint: PartId, flex: Angle) -> Vec<(Piece, Piece)> {
    let pose = body.flexed(&body.rest(), joint, flex);
    body.overlaps(&pose).expect("the pose fits")
}

fn meets(pairs: &[(Piece, Piece)], a: ElementKind, b: ElementKind) -> bool {
    pairs.iter().any(|(one, other)| {
        (one.element == Some(a) && other.element == Some(b))
            || (one.element == Some(b) && other.element == Some(a))
    })
}

fn knee_bend(body: &Body) -> f64 {
    body.range_of(part(body, Role::Shin(Side::Left)))
        .expect("the knee has a range")
        .flex
        .1
        .degrees()
}

// R17: a knee bends until its calf meets its thigh, and less on a more muscular leg.

#[test]
fn a_knee_bends_until_calf_meets_thigh() {
    let body = body();
    let knee = part(&body, Role::Shin(Side::Left));
    let most = knee_bend(&body);
    assert!(
        most < KNEE_LIMIT,
        "flesh stops the knee before its bone does, at {most}°"
    );
    let (calf, thigh) = (
        ElementKind::Calf(Side::Left),
        ElementKind::ThighBack(Side::Left),
    );
    assert!(
        !meets(&touching(&body, knee, degrees(most)), calf, thigh),
        "at its limit the calf only reaches the thigh"
    );
    assert!(
        meets(&touching(&body, knee, degrees(most + 3.0)), calf, thigh),
        "past its limit the calf would go into the thigh"
    );
}

#[test]
fn more_leg_muscle_bends_the_knee_less() {
    let (lean, muscular) = (body(), body_with(&[(Slider::LegMuscle, 2.0)]));
    assert!(
        knee_bend(&muscular) < knee_bend(&lean),
        "a fuller calf and thigh meet sooner: {} against {}",
        knee_bend(&muscular),
        knee_bend(&lean)
    );
}

// R17: every joint is limited by its flesh or by its own limit, and nothing overlaps at rest.

#[test]
fn every_joint_is_limited_by_flesh_or_its_own_limit() {
    let body = body_with(&[(Slider::LegFat, 2.0)]);
    for plan_part in parts()
        .iter()
        .filter(|plan_part| plan_part.parent.is_some())
    {
        let joint = part(&body, plan_part.role);
        let range = body.range_of(joint).expect("every joint has a range");
        let (most, limit) = (range.flex.1.degrees(), plan_part.limits.flex.1);
        assert!(
            touching(&body, joint, degrees(most)).is_empty(),
            "{:?} bent to its limit touches nothing",
            plan_part.role
        );
        if most < limit - 1e-6 {
            assert!(
                !touching(&body, joint, degrees(most + 3.0)).is_empty(),
                "{:?} stops short of its limit only where flesh meets",
                plan_part.role
            );
        } else {
            assert!(
                (most - limit).abs() <= 1e-6,
                "{:?} bends to its own limit",
                plan_part.role
            );
        }
    }
}

#[test]
fn nothing_overlaps_at_rest() {
    for sliders in [
        vec![],
        vec![(Slider::LegFat, 3.0), (Slider::ChestSize, 3.0)],
        vec![(Slider::LegMuscle, 2.0), (Slider::ShoulderWidth, 0.8)],
    ] {
        let body = body_with(&sliders);
        assert_eq!(
            body.overlaps(&body.rest()).expect("the rest pose fits"),
            Vec::new(),
            "nothing overlaps at rest with {sliders:?}"
        );
    }
}
