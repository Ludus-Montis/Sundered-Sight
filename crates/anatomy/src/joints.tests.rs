use quantities::spatial::Angle;

use super::Axes;
use crate::{JointRange, vector::about};

fn axes() -> Axes {
    let Some(axes) = Axes::of([0.0, 0.0, -1.0], [1.0, 0.0, 0.0]) else {
        unreachable!("a leg's axes are square");
    };
    axes
}

fn degrees(low: f64, high: f64) -> (Angle, Angle) {
    let angle = |value: f64| Angle::from_degrees(value).unwrap_or(Angle::ZERO);
    (angle(low), angle(high))
}

fn range() -> JointRange {
    JointRange {
        flex: degrees(-20.0, 90.0),
        side: degrees(-30.0, 30.0),
        twist: degrees(-30.0, 30.0),
    }
}

fn close(a: [f64; 3], b: [f64; 3]) {
    for (x, y) in a.into_iter().zip(b) {
        assert!((x - y).abs() < 1e-9, "{a:?} against {b:?}");
    }
}

#[test]
fn a_bend_about_its_axis_is_all_flex() {
    close(axes().angles(about([1.0, 0.0, 0.0], 0.5)), [0.5, 0.0, 0.0]);
}

#[test]
fn angles_make_the_turn_they_came_from() {
    let axes = axes();
    for angles in [[0.3, 0.2, -0.1], [-0.2, -0.4, 0.5], [1.2, 0.1, 0.0]] {
        close(axes.angles(axes.turn(angles)), angles);
    }
}

#[test]
fn a_turn_is_brought_within_its_range() {
    let axes = axes();
    let within = axes.within(axes.turn([-0.6, 0.2, 0.9]), &range());
    close(
        axes.angles(within),
        [(-20.0_f64).to_radians(), 0.2, 30.0_f64.to_radians()],
    );
    assert!(axes.holds(within, &range()));
    let inside = axes.turn([0.3, 0.1, 0.1]);
    assert_eq!(
        axes.within(inside, &range()),
        inside,
        "a turn in range is kept"
    );
}
