//! A joint's turn as its three angles (spec 0184, 4.2; Decision 0184-11 point 3): how far it
//! flexes about its bending axis, how far it swings to the side, and how far it twists about
//! the way its part runs; and a turn brought within its range.

use quantities::spatial::{Angle, Rotation};

use crate::{
    JointRange,
    vector::{Vector, about, add, between, cross, dot, less, scaled, turned, unit},
};

/// How far past a limit, in radians, a joint may be and still count as within it.
pub(crate) const SLACK: f64 = 1e-6;

/// A joint's axes in its parent's frame: the way its part runs at rest, the axis it bends
/// about (made square to it), and the way bending takes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Axes {
    along: Vector,
    bends: Vector,
    flexes: Vector,
}

impl Axes {
    /// The axes of a part running `along` that bends about `bends`; `None` if they are one way.
    pub(crate) fn of(along: Vector, bends: Vector) -> Option<Axes> {
        let along = unit(along)?;
        let bends = unit(less(bends, scaled(along, dot(bends, along))))?;
        Some(Axes {
            along,
            bends,
            flexes: cross(bends, along),
        })
    }

    /// `turn`'s flex, side and twist, in radians.
    pub(crate) fn angles(&self, turn: Rotation) -> [f64; 3] {
        let way = turned(turn, self.along);
        let flex = libm::atan2(dot(way, self.flexes), dot(way, self.along));
        let side = libm::asin(dot(way, self.bends).clamp(-1.0, 1.0));
        let twist = turn.then(between(self.along, way).inverse());
        let across = turned(twist, self.bends);
        let twist = libm::atan2(
            dot(cross(self.bends, across), self.along),
            dot(self.bends, across),
        );
        [flex, side, twist]
    }

    /// The turn with angles `[flex, side, twist]`.
    pub(crate) fn turn(&self, [flex, side, twist]: [f64; 3]) -> Rotation {
        let bent = add(
            scaled(self.along, libm::cos(flex)),
            scaled(self.flexes, libm::sin(flex)),
        );
        let way = add(
            scaled(bent, libm::cos(side)),
            scaled(self.bends, libm::sin(side)),
        );
        about(self.along, twist).then(between(self.along, way))
    }

    /// Whether `turn` is within `range`.
    pub(crate) fn holds(&self, turn: Rotation, range: &JointRange) -> bool {
        let [flex, side, twist] = self.angles(turn);
        [(flex, range.flex), (side, range.side), (twist, range.twist)]
            .into_iter()
            .all(|(angle, (low, high))| {
                angle >= low.radians() - SLACK && angle <= high.radians() + SLACK
            })
    }

    /// `turn` brought within `range`, each angle held to its limits.
    pub(crate) fn within(&self, turn: Rotation, range: &JointRange) -> Rotation {
        if self.holds(turn, range) {
            return turn;
        }
        let [flex, side, twist] = self.angles(turn);
        let held =
            |angle: f64, (low, high): (Angle, Angle)| angle.max(low.radians()).min(high.radians());
        self.turn([
            held(flex, range.flex),
            held(side, range.side),
            held(twist, range.twist),
        ])
    }
}

#[cfg(test)]
#[path = "joints.tests.rs"]
mod tests;
