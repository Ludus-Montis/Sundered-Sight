//! A small made-up biped for `anatomy`'s rule tests (spec 0184, 4.2: rule tests build small
//! plans in code, apart from the human's numbers, which `game`'s content tests check).
//!
//! Twelve parts: a pelvis; an upper chest with a chest element each side; a head; each side an
//! arm, a thigh with flesh behind it, a shin with a calf, and a foot. The knees are limited by
//! their flesh, every other joint by its own limit. Shares are of the body's height and mass.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]
#![allow(dead_code, reason = "each test file uses some of the support")]

pub mod gait;

use anatomy::{
    Body, Build, CoreKind, Dimension, ElementKind, JointLimits, Limited, Plan, PlanElement,
    PlanPart, Role, Side, Slider, SliderRange, SliderUse,
};
use form::PartId;
use quantities::{motion::Mass, spatial::WorldDistance};

pub const HEIGHT: f64 = 1.8;
pub const MASS: f64 = 80.0;
/// How far the knee bends by its bone alone, in degrees.
pub const KNEE_LIMIT: f64 = 160.0;
/// How far each foot runs forward of its ankle, as a share of the height.
pub const FOOT_LENGTH: f64 = 0.15;

pub fn uses(pairs: &[(Slider, Dimension)]) -> Vec<SliderUse> {
    pairs
        .iter()
        .map(|&(slider, dimension)| SliderUse {
            slider,
            dimension,
            weight: 1.0,
        })
        .collect()
}

fn limits(flex: (f64, f64)) -> JointLimits {
    JointLimits {
        flex,
        side: (-30.0, 30.0),
        twist: (-30.0, 30.0),
    }
}

fn trunk(role: Role, parent: Option<Role>, joint: [f64; 3], length: f64, mass: f64) -> PlanPart {
    PlanPart {
        role,
        parent,
        joint,
        along: [0.0, 0.0, 1.0],
        bends_about: [1.0, 0.0, 0.0],
        core: CoreKind::RoundBox,
        length,
        width: 0.09,
        depth: 0.06,
        mass,
        muscle: 0.3,
        fat: 0.2,
        limits: limits((-20.0, 40.0)),
        limited: Limited::ItsOwn,
        sliders: Vec::new(),
        elements: Vec::new(),
    }
}

fn hanging(
    role: Role,
    parent: Role,
    joint: [f64; 3],
    length: f64,
    width: f64,
    mass: f64,
) -> PlanPart {
    PlanPart {
        role,
        parent: Some(parent),
        joint,
        along: [0.0, 0.0, -1.0],
        bends_about: [1.0, 0.0, 0.0],
        core: CoreKind::RoundCone,
        length,
        width,
        depth: width,
        mass,
        muscle: 0.5,
        fat: 0.2,
        limits: limits((-20.0, 90.0)),
        limited: Limited::ItsOwn,
        sliders: Vec::new(),
        elements: Vec::new(),
    }
}

fn leg_flesh(kind: ElementKind, at: [f64; 3], radii: [f64; 3], mass: f64) -> PlanElement {
    PlanElement {
        kind,
        at,
        radii,
        mass,
        muscle: 0.6,
        fat: 0.3,
        sliders: uses(&[
            (Slider::LegMuscle, Dimension::Muscle),
            (Slider::LegFat, Dimension::Fat),
        ]),
    }
}

#[expect(clippy::too_many_lines, reason = "one side's limbs, read as one table")]
fn side_parts(side: Side) -> Vec<PlanPart> {
    let x = match side {
        Side::Left => -1.0,
        Side::Right => 1.0,
    };
    let mut arm = hanging(
        Role::UpperArm(side),
        Role::UpperChest,
        [0.14 * x, 0.0, 0.16],
        0.15,
        0.025,
        0.05,
    );
    arm.sliders = uses(&[
        (Slider::ShoulderWidth, Dimension::Spread),
        (Slider::ArmMuscle, Dimension::Muscle),
    ]);
    let mut thigh = hanging(
        Role::Thigh(side),
        Role::Pelvis,
        [0.065 * x, 0.0, 0.0],
        0.245,
        0.045,
        0.10,
    );
    thigh.sliders = uses(&[
        (Slider::LegLength, Dimension::Length),
        (Slider::LegMuscle, Dimension::Muscle),
        (Slider::LegFat, Dimension::Fat),
    ]);
    thigh.elements = vec![leg_flesh(
        ElementKind::ThighBack(side),
        [0.0, -0.045, -0.16],
        [0.025, 0.025, 0.07],
        0.01,
    )];
    let mut shin = hanging(
        Role::Shin(side),
        Role::Thigh(side),
        [0.0, 0.0, -0.245],
        0.246,
        0.035,
        0.04,
    );
    shin.bends_about = [-1.0, 0.0, 0.0];
    shin.limits = limits((0.0, KNEE_LIMIT));
    shin.limited = Limited::Flesh;
    shin.sliders = uses(&[(Slider::LegLength, Dimension::Length)]);
    shin.elements = vec![leg_flesh(
        ElementKind::Calf(side),
        [0.0, -0.035, -0.08],
        [0.022, 0.02, 0.055],
        0.005,
    )];
    let mut foot = hanging(
        Role::Foot(side),
        Role::Shin(side),
        [0.0, 0.0, -0.246],
        FOOT_LENGTH,
        0.03,
        0.013,
    );
    foot.along = [0.0, 1.0, 0.0];
    foot.core = CoreKind::RoundBox;
    foot.depth = 0.02;
    foot.limits = limits((-45.0, 30.0));
    vec![arm, thigh, shin, foot]
}

fn chest(side: Side, x: f64) -> PlanElement {
    PlanElement {
        kind: ElementKind::Chest(side),
        at: [0.04 * x, 0.04, 0.1],
        radii: [0.03, 0.02, 0.025],
        mass: 0.005,
        muscle: 0.3,
        fat: 0.6,
        sliders: uses(&[(Slider::ChestSize, Dimension::Size)]),
    }
}

/// The small biped's parts, in order: parents before children.
pub fn parts() -> Vec<PlanPart> {
    let mut upper_chest = trunk(
        Role::UpperChest,
        Some(Role::Pelvis),
        [0.0, 0.0, 0.06],
        0.17,
        0.30,
    );
    upper_chest.sliders = uses(&[(Slider::ShoulderWidth, Dimension::Width)]);
    upper_chest.elements = vec![chest(Side::Left, -1.0), chest(Side::Right, 1.0)];
    let mut head = trunk(
        Role::Head,
        Some(Role::UpperChest),
        [0.0, 0.0, 0.23],
        0.13,
        0.08,
    );
    head.core = CoreKind::RoundCone;
    head.width = 0.05;
    head.depth = 0.05;
    let mut all = vec![
        trunk(Role::Pelvis, None, [0.0, 0.0, 0.0], 0.06, 0.174),
        upper_chest,
        head,
    ];
    all.extend(side_parts(Side::Left));
    all.extend(side_parts(Side::Right));
    all
}

pub fn ranges() -> Vec<SliderRange> {
    [
        (Slider::LegMuscle, 0.5, 2.0),
        (Slider::LegFat, 0.5, 3.0),
        (Slider::LegLength, 0.8, 1.2),
        (Slider::ArmMuscle, 0.5, 2.0),
        (Slider::ShoulderWidth, 0.8, 1.4),
        (Slider::ChestSize, 0.0, 3.0),
        (Slider::MuscleQuality, 0.5, 5.0),
    ]
    .into_iter()
    .map(|(slider, low, high)| SliderRange { slider, low, high })
    .collect()
}

pub fn plan() -> Plan {
    Plan::new(parts(), ranges()).expect("the small biped is a plan")
}

pub fn build() -> Build {
    Build::new(
        WorldDistance::from_metres(HEIGHT).expect("test value is a distance"),
        Mass::from_kilograms(MASS).expect("test value is a mass"),
    )
}

pub fn body_with(sliders: &[(Slider, f64)]) -> Body {
    let build = sliders
        .iter()
        .fold(build(), |build, &(slider, value)| build.with(slider, value));
    plan()
        .build(&build)
        .expect("the build is within its ranges")
}

pub fn body() -> Body {
    body_with(&[])
}

pub fn part(body: &Body, role: Role) -> PartId {
    body.part(role).expect("the small biped has the part")
}

pub fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected} within {tolerance}, got {actual}"
    );
}
