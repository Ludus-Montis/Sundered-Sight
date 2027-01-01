#![expect(
    clippy::float_cmp,
    reason = "a reflection only negates, which is exact"
)]

use anatomy::{Role, Side};

use super::parts;
use crate::format::PlanFile;

const PLAN: &str = r#"{
  parts: [
    { role: "pelvis", core: "box", joint: [0, 0, 0], along: [0, 0, 1], bends_about: [1, 0, 0],
      length: 0.1, width: 0.1, depth: 0.05, mass: 0.6, muscle: 0.3, fat: 0.2,
      limits: { flex: [0, 0], side: [0, 0], twist: [0, 0] } },
    { role: "collarbone", parent: "pelvis", mirrored: true, core: "cone",
      joint: [0.02, 0.01, 0.1], along: [1, 0, 0], bends_about: [0, 1, 0],
      length: 0.1, width: 0.01, depth: 0.01, mass: 0.2, muscle: 0.4, fat: 0.1,
      limits: { flex: [-10, 30], side: [-5, 15], twist: [-10, 20] },
      elements: [{ kind: "shoulder", at: [0.03, 0, -0.02], radii: [0.02, 0.02, 0.03],
        mass: 0, muscle: 0.5, fat: 0.2 }] },
  ],
  sliders: {},
  presets: { male: {} },
}"#;

#[test]
fn a_mirrored_part_is_made_for_both_sides_the_left_reflected() {
    let Ok(file) = json5::from_str::<PlanFile>(PLAN) else {
        unreachable!("the test plan is JSON5");
    };
    let Ok(parts) = parts(&file) else {
        unreachable!("the test plan's names are known");
    };
    let [_, left, right] = parts.as_slice() else {
        unreachable!("a pelvis and two collarbones");
    };
    assert_eq!(
        (left.role, right.role),
        (Role::Collarbone(Side::Left), Role::Collarbone(Side::Right))
    );
    assert_eq!(left.parent, Some(Role::Pelvis), "an unsided parent stays");
    assert_eq!(right.joint, [0.02, 0.01, 0.1]);
    assert_eq!(
        left.joint,
        [-0.02, 0.01, 0.1],
        "a place reflects across the middle"
    );
    assert_eq!(left.along, [-1.0, 0.0, 0.0]);
    assert_eq!(
        left.bends_about,
        [0.0, -1.0, 0.0],
        "an axis reflects as a turn does"
    );
    assert_eq!(left.limits.flex, (-10.0, 30.0), "flex keeps its way");
    assert_eq!(left.limits.side, (-15.0, 5.0), "side runs the other way");
    assert_eq!(left.limits.twist, (-20.0, 10.0), "twist runs the other way");
    let [element] = left.elements.as_slice() else {
        unreachable!("one element");
    };
    assert_eq!(element.at, [-0.03, 0.0, -0.02]);
    assert_eq!(element.kind, anatomy::ElementKind::Shoulder(Side::Left));
}
