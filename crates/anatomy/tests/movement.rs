//! Spec 0184 R18: the values a body gives movement (`specs/0184-a-body.md`, 4.2; Decision
//! 0184-13).
//!
//! Written before the implementation, on the small made-up biped in `support`: the rules, not
//! the character's numbers, which `game`'s content tests check (R23).
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

mod support;

use anatomy::{Body, Role, Side, Slider};
use support::{assert_close, body, body_with, part};

const GRAVITY: f64 = 9.81;

fn rest_height(body: &Body, role: Role) -> f64 {
    body.shape()
        .place(&body.rest())
        .expect("the rest pose fits")
        .get(part(body, role))
        .expect("the part is placed")
        .at
        .z_metres()
}

// R18: the step is the knee, the legs the hip, the mantle's reach the upper chest.

#[test]
fn the_step_is_the_knee() {
    let body = body();
    assert_close(
        body.step_height().metres(),
        rest_height(&body, Role::Shin(Side::Left)),
        1e-9,
    );
}

#[test]
fn the_legs_are_the_hip() {
    let body = body();
    assert_close(
        body.leg_length().metres(),
        rest_height(&body, Role::Thigh(Side::Left)),
        1e-9,
    );
    let longer = body_with(&[(Slider::LegLength, 1.2)]);
    assert!(longer.leg_length().metres() > body.leg_length().metres());
}

#[test]
fn the_mantle_reach_is_the_upper_chest() {
    let body = body();
    assert_close(
        body.mantle_reach().metres(),
        rest_height(&body, Role::UpperChest),
        1e-9,
    );
}

// R18: walking and running come from the legs' length, as animals' natural speeds do.

#[test]
fn walking_and_running_come_from_the_legs() {
    for body in [body(), body_with(&[(Slider::LegLength, 1.2)])] {
        let legs = body.leg_length().metres();
        assert_close(
            body.walking_speed().metres_per_second(),
            (0.25 * GRAVITY * legs).sqrt(),
            1e-9,
        );
        assert_close(
            body.running_speed().metres_per_second(),
            (GRAVITY * legs).sqrt(),
            1e-9,
        );
    }
}

// R18: strength follows the legs' muscle and its quality; turning, resistance to it.

#[test]
fn strength_follows_muscle_and_its_quality() {
    let base = body();
    assert!(
        body_with(&[(Slider::LegMuscle, 2.0)]).strength().newtons() > base.strength().newtons()
    );
    assert_close(
        body_with(&[(Slider::MuscleQuality, 0.5)])
            .strength()
            .newtons(),
        0.5 * base.strength().newtons(),
        1e-9,
    );
    // The arms' muscle adds nothing to the legs' push: at the same mass it is no stronger.
    assert!(
        body_with(&[(Slider::ArmMuscle, 2.0)]).strength().newtons() <= base.strength().newtons()
    );
}

#[test]
fn a_body_harder_to_turn_turns_slower() {
    let (base, broad) = (body(), body_with(&[(Slider::ShoulderWidth, 1.4)]));
    assert_close(
        broad.strength().newtons(),
        base.strength().newtons(),
        1e-6 * base.strength().newtons(),
    );
    assert!(
        broad.turn_rate().turns_per_second() < base.turn_rate().turns_per_second(),
        "mass spread wider turns slower"
    );
}

// R18: the tuck, and the capsule round the standing figure.

#[test]
fn a_fleshier_leg_tucks_less() {
    let (lean, fleshy) = (
        body(),
        body_with(&[(Slider::LegMuscle, 2.0), (Slider::LegFat, 3.0)]),
    );
    assert!(lean.tuck().metres() > 0.0);
    assert!(lean.tuck().metres() < lean.leg_length().metres());
    assert!(
        fleshy.tuck().metres() < lean.tuck().metres(),
        "a knee that bends less lifts the feet less"
    );
}

#[test]
fn the_capsule_holds_the_standing_figure() {
    // Point 5 (owner, 2027-01-01): it holds the trunk, head and collarbones; the arms and legs
    // reach past it until 4.3.
    let body = body();
    let trunk: Vec<_> = [Role::Pelvis, Role::UpperChest, Role::Head]
        .into_iter()
        .filter_map(|role| body.part(role))
        .collect();
    let extent = body
        .extent_of(&body.rest(), &trunk)
        .expect("the rest pose fits");
    assert!(body.capsule_radius().metres() >= extent.radius.metres());
    let whole = body.extent(&body.rest()).expect("the rest pose fits");
    assert_close(body.height().metres(), whole.highest.z_metres(), 1e-9);
    let broad = body_with(&[(Slider::ShoulderWidth, 1.4)]);
    assert!(
        broad.capsule_radius().metres() > body.capsule_radius().metres(),
        "broader shoulders need a wider capsule"
    );
}
