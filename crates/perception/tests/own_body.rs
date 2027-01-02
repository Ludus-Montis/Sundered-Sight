//! Spec 0184 R25 (`specs/0184-a-body.md`, 4.2; Decision 0184-14): the character feels its own
//! body, and perception holds its latest pose for the frontend, never an older one.
//!
//! Written after the implementation, for the mutants #234's run found uncaught: a one-part body
//! felt standing at one height, then another.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

mod fixtures;

use std::sync::Arc;

use fixtures::{at, background};
use form::{BodyPart, BodyShape, Placement, Pose, Shape};
use observation::{Noticed, Observation, ObserverId, PerceivedPosition, SenseKind};
use perception::Perception;
use quantities::{
    spatial::{Direction, Rotation, WorldDisplacement, WorldDistance},
    time::{SimDuration, SimTime},
};

/// A body of one part, a ball 0.2 m round.
fn shape() -> Arc<BodyShape> {
    let part = BodyPart {
        parent: None,
        joint: WorldDisplacement::ZERO,
        along: Direction::from_components(0.0, 0.0, 1.0).expect("up is a direction"),
        core: Shape::Ellipsoid {
            radii: [WorldDistance::from_metres(0.2).expect("a radius"); 3],
        },
        elements: Vec::new(),
    };
    Arc::new(BodyShape::new(vec![part]).expect("one part is a shape"))
}

/// Its pose standing `height` up.
fn standing(height: f64) -> Pose {
    let at = WorldDisplacement::from_metres(0.0, 0.0, height).expect("a height");
    Pose::new(
        Placement {
            at,
            turn: Rotation::IDENTITY,
        },
        Vec::new(),
    )
}

/// The body sense's report, on `tick`, of the body standing `height` up.
fn felt(height: f64, tick: u64) -> Observation {
    Observation {
        observer: ObserverId::new(0),
        sense: SenseKind::Body,
        when: SimTime::START + SimDuration::from_ticks(tick),
        noticed: Noticed::Body {
            shape: shape(),
            pose: standing(height),
            position: PerceivedPosition::At {
                at: at(0.0, 0.0, 0.0),
                precision: WorldDistance::ZERO,
            },
        },
    }
}

fn own_height(perception: &Perception) -> Option<f64> {
    perception
        .own_pose()
        .map(|(_, pose)| pose.root().at.z_metres())
}

fn after(observations: &[Observation]) -> Perception {
    let mut perception = Perception::knowing(background());
    for observation in observations {
        perception.believe(observation);
    }
    perception
}

#[test]
fn an_unfelt_body_has_no_pose() {
    assert_eq!(own_height(&after(&[])), None);
}

#[test]
fn the_felt_pose_is_held() {
    assert_eq!(own_height(&after(&[felt(1.0, 1)])), Some(1.0));
}

#[test]
fn a_later_pose_replaces_the_held_one() {
    assert_eq!(own_height(&after(&[felt(1.0, 1), felt(0.9, 2)])), Some(0.9));
}

#[test]
fn an_older_pose_doesnt_replace_a_later_one() {
    assert_eq!(own_height(&after(&[felt(0.9, 2), felt(1.0, 1)])), Some(0.9));
}

#[test]
fn a_pose_of_the_same_tick_replaces_the_held_one() {
    assert_eq!(own_height(&after(&[felt(1.0, 2), felt(0.9, 2)])), Some(0.9));
}

#[test]
fn the_pose_belongs_to_the_body_belief() {
    let perception = after(&[felt(1.0, 1), felt(0.9, 2)]);
    let (id, _) = perception.own_pose().expect("the body was felt");
    assert!(
        perception.beliefs().any(|belief| belief.id == id),
        "the pose is of a belief held"
    );
}
