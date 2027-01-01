//! Spec 0184 R16: a plan and a body built from it (`specs/0184-a-body.md`, 4.2; Decisions
//! 0184-9, 0184-10, 0184-12, 0184-13).
//!
//! Written before the implementation, on the small made-up biped in `support`. A plan holds
//! the parts, their joints, limits and shares; a body is a plan built at a height, a mass and
//! its sliders, each slider within its range, every unnamed one at 1.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

mod support;

use anatomy::{BuildError, Limited, Plan, PlanError, Role, Side, Slider};
use form::Shape;
use quantities::{motion::Mass, spatial::WorldDistance};
use support::{MASS, assert_close, body, body_with, build, part, parts, plan, ranges};

fn total_mass(body: &anatomy::Body) -> f64 {
    body.shape()
        .parts()
        .iter()
        .enumerate()
        .map(|(index, _)| {
            body.mass_of(form::PartId::new(index))
                .expect("every part has a mass")
                .kilograms()
        })
        .sum()
}

// R16: a plan is a tree whose shares weigh the whole body, with flesh wherever flesh limits.

#[test]
fn a_plan_needs_its_parents_first() {
    let mut out_of_order = parts();
    out_of_order.swap(4, 5); // the left shin before its thigh
    assert_eq!(
        Plan::new(out_of_order, ranges()).map(|_| ()),
        Err(PlanError::ParentAfterChild(Role::Shin(Side::Left)))
    );
    let mut orphan = parts();
    orphan.retain(|part| part.role != Role::Thigh(Side::Right));
    assert_eq!(
        Plan::new(orphan, ranges()).map(|_| ()),
        Err(PlanError::UnknownParent(Role::Shin(Side::Right)))
    );
    assert_eq!(
        Plan::new(Vec::new(), ranges()).map(|_| ()),
        Err(PlanError::Empty)
    );
}

#[test]
fn a_plan_weighs_all_of_a_body() {
    let mut light = parts();
    light[0].mass = 0.1; // the pelvis's share short by 0.074
    let refused = Plan::new(light, ranges()).map(|_| ());
    assert!(
        matches!(refused, Err(PlanError::MassDoesntAddUp { .. })),
        "shares that don't sum to the whole body are refused, got {refused:?}"
    );
}

#[test]
fn a_joint_limited_by_flesh_needs_flesh_on_both_sides() {
    let mut no_calf = parts();
    for part in &mut no_calf {
        if part.role == Role::Shin(Side::Left) {
            let calf_mass: f64 = part.elements.iter().map(|element| element.mass).sum();
            part.elements.clear();
            part.mass += calf_mass;
        }
    }
    assert_eq!(
        Plan::new(no_calf, ranges()).map(|_| ()),
        Err(PlanError::NoFleshAt(Role::Shin(Side::Left)))
    );
    // Marked as its own limit's, the same knee needs no flesh.
    let mut bony = parts();
    for part in &mut bony {
        if part.role == Role::Shin(Side::Left) {
            let calf_mass: f64 = part.elements.iter().map(|element| element.mass).sum();
            part.elements.clear();
            part.mass += calf_mass;
            part.limited = Limited::ItsOwn;
        }
    }
    assert!(Plan::new(bony, ranges()).is_ok());
}

// R16: a body weighs what it was built to, stands its height, and mirrors left and right.

#[test]
fn the_parts_weigh_what_the_body_does() {
    for sliders in [
        vec![],
        vec![(Slider::LegFat, 3.0), (Slider::ChestSize, 0.0)],
        vec![(Slider::LegMuscle, 2.0), (Slider::ShoulderWidth, 1.4)],
    ] {
        let body = body_with(&sliders);
        assert_close(total_mass(&body), MASS, 1e-9);
        assert_close(body.mass().kilograms(), MASS, 1e-9);
    }
}

#[test]
fn at_rest_a_body_stands_its_height() {
    for height in [1.5, 1.8, 2.1] {
        let built = plan()
            .build(&anatomy::Build::new(
                WorldDistance::from_metres(height).expect("test value is a distance"),
                Mass::from_kilograms(MASS).expect("test value is a mass"),
            ))
            .expect("the build is within its ranges");
        let extent = built.extent(&built.rest()).expect("the rest pose fits");
        assert_close(extent.lowest.z_metres(), 0.0, 1e-9);
        assert_close(extent.highest.z_metres(), height, 1e-9);
        assert_close(built.height().metres(), height, 1e-9);
    }
}

#[test]
fn left_and_right_mirror() {
    let body = body();
    let placed = body
        .shape()
        .place(&body.rest())
        .expect("the rest pose fits");
    for (left, right) in [
        (Role::Thigh(Side::Left), Role::Thigh(Side::Right)),
        (Role::Shin(Side::Left), Role::Shin(Side::Right)),
        (Role::UpperArm(Side::Left), Role::UpperArm(Side::Right)),
    ] {
        let (l, r) = (part(&body, left), part(&body, right));
        let (at_l, at_r) = (
            placed.get(l).expect("placed").at,
            placed.get(r).expect("placed").at,
        );
        assert_close(at_l.x_metres(), -at_r.x_metres(), 1e-9);
        assert_close(at_l.y_metres(), at_r.y_metres(), 1e-9);
        assert_close(at_l.z_metres(), at_r.z_metres(), 1e-9);
        assert_close(
            body.mass_of(l).expect("weighed").kilograms(),
            body.mass_of(r).expect("weighed").kilograms(),
            1e-12,
        );
    }
}

#[test]
fn a_slider_out_of_its_range_is_refused() {
    let refused = plan().build(&build().with(Slider::LegMuscle, 5.0));
    assert_eq!(
        refused.map(|_| ()),
        Err(BuildError::OutOfRange {
            slider: Slider::LegMuscle,
            value: 5.0,
            low: 0.5,
            high: 2.0,
        })
    );
    // A slider the plan gives no range stays at 1.
    let fixed = plan().build(&build().with(Slider::BellySize, 1.2));
    assert!(matches!(
        fixed,
        Err(BuildError::OutOfRange {
            slider: Slider::BellySize,
            ..
        })
    ));
}

// R16: fat weighs but doesn't push; muscle quality pushes but doesn't weigh.

#[test]
fn fat_weighs_but_doesnt_push() {
    let (lean, fat) = (body(), body_with(&[(Slider::LegFat, 3.0)]));
    let thigh = part(&lean, Role::Thigh(Side::Left));
    assert!(
        fat.mass_of(thigh).expect("weighed").kilograms()
            > lean.mass_of(thigh).expect("weighed").kilograms(),
        "more fat weighs more"
    );
    assert!(
        fat.strength().newtons() <= lean.strength().newtons(),
        "fat adds no strength"
    );
    let stronger = body_with(&[(Slider::LegMuscle, 2.0)]);
    assert!(stronger.strength().newtons() > lean.strength().newtons());
}

#[test]
fn muscle_quality_pushes_but_doesnt_weigh() {
    let (human, potent) = (body(), body_with(&[(Slider::MuscleQuality, 2.5)]));
    assert_close(
        potent.strength().newtons(),
        2.5 * human.strength().newtons(),
        1e-9,
    );
    assert_eq!(potent.shape(), human.shape(), "its shape is unchanged");
    let thigh = part(&human, Role::Thigh(Side::Left));
    assert_close(
        potent.mass_of(thigh).expect("weighed").kilograms(),
        human.mass_of(thigh).expect("weighed").kilograms(),
        1e-12,
    );
}

#[test]
fn an_element_near_zero_all_but_vanishes() {
    let flat = body_with(&[(Slider::ChestSize, 0.0)]);
    let upper_chest = part(&flat, Role::UpperChest);
    let chest = flat
        .shape()
        .parts()
        .get(upper_chest.index())
        .expect("the upper chest is a part");
    assert_eq!(
        chest.elements.len(),
        2,
        "the elements stay, all but vanished"
    );
    for element in &chest.elements {
        let Shape::Ellipsoid { radii } = element.shape else {
            panic!("a surface element is an ellipsoid");
        };
        for radius in radii {
            assert!(
                radius.metres() <= 0.005,
                "an element near zero is under 5 mm"
            );
        }
    }
}

// R16: a body sees from its head (spec 0184, 4.2 point 8): its shape's eyes are on the head.

#[test]
fn a_body_sees_from_its_head() {
    let body = body();
    let (part, _) = body.shape().eyes().expect("a body with a head has eyes");
    assert_eq!(part, support::part(&body, Role::Head));
}
