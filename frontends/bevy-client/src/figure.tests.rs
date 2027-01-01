//! Spec 0184 R26: the figure drawn (`specs/0184-a-body.md`, 4.2). Written before the
//! implementation, on a small made-up shape: a pelvis 1 m up, a thigh hanging 0.1 m east of it
//! with flesh behind, and a shin 0.45 m below the thigh.

use super::*;
use bevy::math::Vec3;
use form::{BodyPart, BodyShape, Element, PartId, Placement, Pose, Shape};
use quantities::spatial::{
    Angle, Direction, Rotation, WorldCoordinate, WorldDisplacement, WorldDistance, WorldPosition,
};

const TOLERANCE: f32 = 1e-5;

fn metres(value: f64) -> WorldDistance {
    WorldDistance::from_metres(value).expect("test value is a distance")
}

fn offset(x: f64, y: f64, z: f64) -> WorldDisplacement {
    WorldDisplacement::from_metres(x, y, z).expect("test value is a displacement")
}

fn feet(x: f64, y: f64, z: f64) -> WorldPosition {
    let c = |m| WorldCoordinate::from_metres(m).expect("test value is a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

fn up() -> Direction {
    Direction::from_components(0.0, 0.0, 1.0).expect("up is a direction")
}

fn down() -> Direction {
    Direction::from_components(0.0, 0.0, -1.0).expect("down is a direction")
}

fn limb(length: f64) -> Shape {
    Shape::RoundCone {
        length: metres(length),
        start_radius: metres(0.06),
        end_radius: metres(0.05),
    }
}

fn legs() -> BodyShape {
    BodyShape::new(vec![
        BodyPart {
            parent: None,
            joint: offset(0.0, 0.0, 0.0),
            along: up(),
            core: Shape::RoundBox {
                half_extents: [metres(0.15), metres(0.1), metres(0.1)],
                rounding: metres(0.03),
            },
            elements: Vec::new(),
        },
        BodyPart {
            parent: Some(PartId::new(0)),
            joint: offset(0.1, 0.0, 0.0),
            along: down(),
            core: limb(0.4),
            elements: vec![Element {
                at: offset(0.0, -0.05, -0.2),
                turn: Rotation::IDENTITY,
                shape: Shape::Ellipsoid {
                    radii: [metres(0.05), metres(0.04), metres(0.12)],
                },
            }],
        },
        BodyPart {
            parent: Some(PartId::new(1)),
            joint: offset(0.0, 0.0, -0.45),
            along: down(),
            core: limb(0.4),
            elements: Vec::new(),
        },
    ])
    .expect("the legs are a body shape")
}

fn standing(turns: Vec<Rotation>) -> Pose {
    Pose::new(
        Placement {
            at: offset(0.0, 0.0, 1.0),
            turn: Rotation::IDENTITY,
        },
        turns,
    )
}

fn about_east(degrees: f64) -> Rotation {
    Rotation::about(
        Direction::from_components(1.0, 0.0, 0.0).expect("east"),
        Angle::from_degrees(degrees).expect("an angle"),
    )
}

fn assert_at(actual: Vec3, expected: Vec3) {
    assert!(
        actual.distance(expected) <= TOLERANCE,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn the_figure_has_a_shape_per_part_and_element() {
    let pieces = pieces(
        feet(2.0, 3.0, 0.0),
        &legs(),
        &standing(vec![Rotation::IDENTITY; 2]),
    );

    assert_eq!(pieces.len(), 4, "three parts and one element");
    // Part by part, each core then its elements. Bevy's axes: (x, z, -y).
    assert!(matches!(pieces[0].shape, PieceShape::RoundBox { .. }));
    assert_at(pieces[0].at, Vec3::new(2.0, 1.0, -3.0));
    assert!(matches!(pieces[1].shape, PieceShape::RoundCone { .. }));
    assert_at(pieces[1].at, Vec3::new(2.1, 1.0, -3.0));
    assert!(matches!(pieces[2].shape, PieceShape::Ellipsoid { .. }));
    assert_at(pieces[2].at, Vec3::new(2.1, 0.8, -2.95));
    assert_at(pieces[3].at, Vec3::new(2.1, 0.55, -3.0));
}

#[test]
fn pieces_follow_the_pose() {
    let raised = standing(vec![about_east(90.0), Rotation::IDENTITY]);

    let pieces = pieces(feet(2.0, 3.0, 0.0), &legs(), &raised);

    // The thigh raised a quarter turn forward: its shin swings up in front, to the north.
    assert_at(pieces[1].at, Vec3::new(2.1, 1.0, -3.0));
    assert_at(pieces[3].at, Vec3::new(2.1, 1.0, -3.45));
}

#[test]
fn first_person_sits_at_the_eyes() {
    let seeing = legs()
        .seeing_from(PartId::new(0), offset(0.0, 0.1, 0.8))
        .expect("the pelvis is a part");

    let eyes = eyes(
        feet(2.0, 3.0, 0.0),
        &seeing,
        &standing(vec![Rotation::IDENTITY; 2]),
    );

    assert_at(eyes.expect("the shape has eyes"), Vec3::new(2.0, 1.8, -3.1));
}

#[test]
fn a_figure_without_eyes_has_no_first_person() {
    assert_eq!(
        eyes(
            feet(0.0, 0.0, 0.0),
            &legs(),
            &standing(vec![Rotation::IDENTITY; 2])
        ),
        None
    );
}
