//! Spec 0184 R15: a body's shape and pose, as plain data (`specs/0184-a-body.md`, 4.2;
//! Decision 0184-15 point 3).
//!
//! Written before the implementation. A body's shape is its parts on their joint tree, each
//! hanging from its parent at a joint, in the parent's frame; a pose is where its root is and
//! how each other part is turned at its joint. Placing a shape in a pose says where each part
//! is, from the body's feet. The bodies here are small made-up ones: the rule, not a human.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use form::{BodyPart, BodyShape, BodyShapeError, PartId, Placement, Placements, Pose, Shape};
use quantities::spatial::{Angle, Direction, Rotation, WorldDisplacement, WorldDistance};

const TOLERANCE: f64 = 1e-9;

fn metres(value: f64) -> WorldDistance {
    WorldDistance::from_metres(value).expect("test value is a distance")
}

fn offset(x: f64, y: f64, z: f64) -> WorldDisplacement {
    WorldDisplacement::from_metres(x, y, z).expect("test value is a displacement")
}

fn about_east(degrees: f64) -> Rotation {
    Rotation::about(
        Direction::from_components(1.0, 0.0, 0.0).expect("east is a direction"),
        Angle::from_degrees(degrees).expect("test value is an angle"),
    )
}

fn limb(length: f64) -> Shape {
    Shape::RoundCone {
        length: metres(length),
        start_radius: metres(0.06),
        end_radius: metres(0.05),
    }
}

fn down() -> Direction {
    Direction::from_components(0.0, 0.0, -1.0).expect("down is a direction")
}

fn part(parent: Option<usize>, joint: WorldDisplacement) -> BodyPart {
    BodyPart {
        parent: parent.map(part_id),
        joint,
        along: down(),
        core: limb(0.4),
        elements: Vec::new(),
    }
}

fn part_id(index: usize) -> PartId {
    PartId::new(index)
}

/// A pelvis 1 m up, two thighs hanging 0.1 m to either side of it, and a shin 0.45 m below the
/// first thigh: parts 0 (pelvis), 1 and 2 (thighs), 3 (the first thigh's shin).
fn legs() -> BodyShape {
    BodyShape::new(vec![
        BodyPart {
            parent: None,
            joint: offset(0.0, 0.0, 0.0),
            along: Direction::from_components(0.0, 0.0, 1.0).expect("up is a direction"),
            core: Shape::RoundBox {
                half_extents: [metres(0.15), metres(0.1), metres(0.1)],
                rounding: metres(0.03),
            },
            elements: Vec::new(),
        },
        part(Some(0), offset(0.1, 0.0, 0.0)),
        part(Some(0), offset(-0.1, 0.0, 0.0)),
        part(Some(1), offset(0.0, 0.0, -0.45)),
    ])
    .expect("the legs are a body shape")
}

fn standing(at_height: f64, turns: Vec<Rotation>) -> Pose {
    Pose::new(
        Placement {
            at: offset(0.0, 0.0, at_height),
            turn: Rotation::IDENTITY,
        },
        turns,
    )
}

fn rest() -> Pose {
    standing(1.0, vec![Rotation::IDENTITY; 3])
}

fn at(placements: &Placements, index: usize) -> (f64, f64, f64) {
    let placement = placements
        .get(part_id(index))
        .expect("every part is placed");
    (
        placement.at.x_metres(),
        placement.at.y_metres(),
        placement.at.z_metres(),
    )
}

fn assert_near(actual: (f64, f64, f64), expected: (f64, f64, f64)) {
    let close = (actual.0 - expected.0).abs() <= TOLERANCE
        && (actual.1 - expected.1).abs() <= TOLERANCE
        && (actual.2 - expected.2).abs() <= TOLERANCE;
    assert!(close, "expected about {expected:?}, got {actual:?}");
}

// R15: a shape is a tree with one root, first, and every parent before its child.

#[test]
fn a_body_shape_needs_its_parents_first() {
    let shape = BodyShape::new(vec![
        part(None, offset(0.0, 0.0, 0.0)),
        part(Some(2), offset(0.0, 0.0, -0.4)),
        part(Some(0), offset(0.1, 0.0, 0.0)),
    ]);
    assert_eq!(shape, Err(BodyShapeError::ParentNotBefore(part_id(1))));
}

#[test]
fn a_body_shape_has_one_root() {
    assert_eq!(BodyShape::new(Vec::new()), Err(BodyShapeError::Empty));
    let two_roots = BodyShape::new(vec![
        part(None, offset(0.0, 0.0, 0.0)),
        part(None, offset(0.0, 0.0, 0.0)),
    ]);
    assert_eq!(two_roots, Err(BodyShapeError::TwoRoots(part_id(1))));
    let root_last = BodyShape::new(vec![
        part(Some(1), offset(0.0, 0.0, -0.4)),
        part(None, offset(0.0, 0.0, 0.0)),
    ]);
    assert_eq!(root_last, Err(BodyShapeError::RootNotFirst));
}

#[test]
fn a_long_chain_is_a_body_shape() {
    // A tail, a tentacle: 200 parts each hanging 5 cm below the last.
    let chain: Vec<BodyPart> = (0..200)
        .map(|index| {
            if index == 0 {
                part(None, offset(0.0, 0.0, 0.0))
            } else {
                part(Some(index - 1), offset(0.0, 0.0, -0.05))
            }
        })
        .collect();
    let shape = BodyShape::new(chain).expect("a long chain is a body shape");
    assert_eq!(shape.parts().len(), 200);
    let placed = shape
        .place(&standing(10.0, vec![Rotation::IDENTITY; 199]))
        .expect("the pose fits");
    assert_near(at(&placed, 199), (0.0, 0.0, 10.0 - 199.0 * 0.05));
}

// R15: at rest every part hangs from its joint; a turn moves only what hangs below it.

#[test]
fn at_rest_parts_hang_from_their_joints() {
    let placed = legs().place(&rest()).expect("the rest pose fits");
    assert_near(at(&placed, 0), (0.0, 0.0, 1.0));
    assert_near(at(&placed, 1), (0.1, 0.0, 1.0));
    assert_near(at(&placed, 2), (-0.1, 0.0, 1.0));
    assert_near(at(&placed, 3), (0.1, 0.0, 0.55));
}

#[test]
fn placements_list_every_part_in_order() {
    let placed = legs().place(&rest()).expect("the rest pose fits");
    let listed: Vec<_> = placed.iter().collect();
    assert_eq!(listed.len(), legs().parts().len(), "every part is listed");
    for (index, (part, placement)) in listed.into_iter().enumerate() {
        assert_eq!(part, part_id(index), "in order");
        assert_eq!(Some(placement), placed.get(part), "each where it is");
    }
}

#[test]
fn a_turn_moves_only_what_hangs_below() {
    // The first thigh raised a quarter turn forward, about east: its shin swings up in front.
    let raised = standing(
        1.0,
        vec![about_east(90.0), Rotation::IDENTITY, Rotation::IDENTITY],
    );
    let placed = legs().place(&raised).expect("the pose fits");
    assert_near(at(&placed, 0), (0.0, 0.0, 1.0));
    assert_near(at(&placed, 1), (0.1, 0.0, 1.0));
    assert_near(at(&placed, 2), (-0.1, 0.0, 1.0));
    assert_near(at(&placed, 3), (0.1, 0.45, 1.0));
    // The shin carries its thigh's turn; the other thigh has none.
    let shin = placed.get(part_id(3)).expect("the shin is placed");
    let other = placed.get(part_id(2)).expect("the other thigh is placed");
    assert!(shin.turn.angle_to(about_east(90.0)).degrees().abs() <= 1e-7);
    assert!(other.turn.angle_to(Rotation::IDENTITY).degrees().abs() <= 1e-7);
}

#[test]
fn the_root_carries_the_whole_body() {
    // Moved 2 m east and turned a quarter forward, the whole body goes with it.
    let leaning = Pose::new(
        Placement {
            at: offset(2.0, 0.0, 1.0),
            turn: about_east(90.0),
        },
        vec![Rotation::IDENTITY; 3],
    );
    let placed = legs().place(&leaning).expect("the pose fits");
    assert_near(at(&placed, 1), (2.1, 0.0, 1.0));
    assert_near(at(&placed, 3), (2.1, 0.45, 1.0));
}

#[test]
fn a_pose_must_fit_its_shape() {
    let short = standing(1.0, vec![Rotation::IDENTITY; 2]);
    assert_eq!(
        legs().place(&short),
        Err(BodyShapeError::PoseDoesNotFit { turns: 2, parts: 4 })
    );
}

// R15: a pose a share of the way to another turns each joint that share.

#[test]
fn a_pose_between_two_turns_each_joint_between() {
    let from = rest();
    let to = Pose::new(
        Placement {
            at: offset(0.0, 0.2, 1.0),
            turn: Rotation::IDENTITY,
        },
        vec![about_east(90.0), about_east(-40.0), Rotation::IDENTITY],
    );
    let mut between = rest();
    from.towards_into(&to, 0.5, &mut between)
        .expect("the poses fit each other");
    let turn = |pose: &Pose, index| pose.turn(part_id(index)).expect("the part has a turn");
    assert!((turn(&between, 1).angle_to(about_east(45.0)).degrees()).abs() <= 1e-7);
    assert!((turn(&between, 2).angle_to(about_east(-20.0)).degrees()).abs() <= 1e-7);
    assert!((turn(&between, 3).angle_to(Rotation::IDENTITY).degrees()).abs() <= 1e-7);
    let root = between.root().at;
    assert_near(
        (root.x_metres(), root.y_metres(), root.z_metres()),
        (0.0, 0.1, 1.0),
    );
    // The root has no turn of its own at a joint.
    assert_eq!(between.turn(part_id(0)), None);
}

#[test]
fn an_unturned_pose_fits_its_shape_with_no_turn() {
    let shape = legs();
    let pose = Pose::unturned(&shape);
    let placed = shape.place(&pose).expect("an unturned pose fits its shape");
    assert_near(at(&placed, 0), (0.0, 0.0, 0.0));
    assert_near(at(&placed, 3), (0.1, 0.0, -0.45));
    for index in 1..shape.parts().len() {
        assert_eq!(pose.turn(part_id(index)), Some(Rotation::IDENTITY));
    }
}

#[test]
fn a_share_outside_the_way_is_held_to_its_ends() {
    let from = rest();
    let to = Pose::new(
        Placement {
            at: offset(0.0, 0.2, 1.0),
            turn: Rotation::IDENTITY,
        },
        vec![about_east(90.0), Rotation::IDENTITY, Rotation::IDENTITY],
    );
    let mut between = rest();
    for (share, end) in [(-0.5, &from), (f64::NAN, &from), (1.5, &to)] {
        from.towards_into(&to, share, &mut between)
            .expect("the poses fit each other");
        assert_eq!(&between, end, "a share of {share} is held at its end");
    }
}

#[test]
fn poses_of_different_bodies_dont_mix() {
    let mut out = rest();
    let other = standing(1.0, vec![Rotation::IDENTITY; 5]);
    assert!(rest().towards_into(&other, 0.5, &mut out).is_err());
}

// R15: a shape may say where its eyes are, on one of its parts, for first person and for sight
// (spec 0184, 4.2 point 8).

#[test]
fn the_eyes_sit_on_their_part() {
    assert_eq!(legs().eyes(), None, "a shape has no eyes until given them");
    let seeing = legs()
        .seeing_from(part_id(0), offset(0.0, 0.1, 0.2))
        .expect("the pelvis is a part");
    assert_eq!(seeing.eyes(), Some((part_id(0), offset(0.0, 0.1, 0.2))));
    assert_eq!(
        legs().seeing_from(part_id(9), offset(0.0, 0.0, 0.0)),
        Err(BodyShapeError::NoSuchPart(part_id(9)))
    );
}
