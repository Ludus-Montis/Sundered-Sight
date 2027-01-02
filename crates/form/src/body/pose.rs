use super::{BodyShape, PartId, Placement, PoseError};
use quantities::spatial::{Rotation, WorldDisplacement};

/// A body's pose (spec 0184, 4.2): where its root is, from its feet, and how each other part is
/// turned at its joint, in its parent's frame. One turn for each part but the root.
#[derive(Debug, Clone, PartialEq)]
pub struct Pose {
    root: Placement,
    turns: Vec<Rotation>,
}

impl Pose {
    /// A pose with its root at `root` and `turns`, one for each part after the root, in order.
    pub fn new(root: Placement, turns: Vec<Rotation>) -> Pose {
        Pose { root, turns }
    }

    /// A pose of `shape` with no joint turned, its root at the feet, unturned: the pose a figure
    /// is drawn in before its first pose comes.
    pub fn unturned(shape: &BodyShape) -> Pose {
        Pose {
            root: Placement {
                at: WorldDisplacement::ZERO,
                turn: Rotation::IDENTITY,
            },
            turns: vec![Rotation::IDENTITY; shape.parts().len().saturating_sub(1)],
        }
    }

    /// Where the root is and how it is turned.
    pub fn root(&self) -> Placement {
        self.root
    }

    /// How `part` is turned at its joint; `None` for the root, which has no joint, or a part
    /// the pose doesn't have.
    pub fn turn(&self, part: PartId) -> Option<Rotation> {
        let index = part.index().checked_sub(1)?;
        self.turns.get(index).copied()
    }

    /// Its turns: one for each part after the root, in order.
    pub(super) fn turns(&self) -> &[Rotation] {
        &self.turns
    }

    /// Rewrites this pose in place: `root`, and `turns` for the parts after it, so a pose kept
    /// from tick to tick is remade without allocating.
    ///
    /// # Errors
    /// - [`PoseError::Mismatch`] if `turns` isn't one for each of its parts after the root.
    pub fn set(&mut self, root: Placement, turns: &[Rotation]) -> Result<(), PoseError> {
        if turns.len() != self.turns.len() {
            return Err(PoseError::Mismatch);
        }
        self.root = root;
        self.turns.copy_from_slice(turns);
        Ok(())
    }

    /// The pose `share` of the way from this one to `other`, written into `into`, which must be
    /// of the same body: each joint turned that share of the way, the root moved and turned so.
    /// The share is held to 0 to 1, a NaN taken as 0, so the blend never leaves the two poses.
    /// Writes into a pose kept for it, so blending allocates nothing.
    ///
    /// # Errors
    /// - [`PoseError::Mismatch`] if the three poses aren't of bodies with the same parts.
    pub fn towards_into(&self, other: &Pose, share: f64, into: &mut Pose) -> Result<(), PoseError> {
        let parts = self.turns.len();
        if other.turns.len() != parts || into.turns.len() != parts {
            return Err(PoseError::Mismatch);
        }
        into.root = Placement {
            at: between(self.root.at, other.root.at, share),
            turn: self.root.turn.towards(other.root.turn, share),
        };
        for ((out, from), to) in into.turns.iter_mut().zip(&self.turns).zip(&other.turns) {
            *out = from.towards(*to, share);
        }
        Ok(())
    }
}

/// The point `share` of the way from `from` to `to`, the share held to 0 to 1.
fn between(from: WorldDisplacement, to: WorldDisplacement, share: f64) -> WorldDisplacement {
    let share = if share.is_nan() {
        0.0
    } else {
        share.clamp(0.0, 1.0)
    };
    let part = |a: f64, b: f64| a + (b - a) * share;
    WorldDisplacement::from_metres(
        part(from.x_metres(), to.x_metres()),
        part(from.y_metres(), to.y_metres()),
        part(from.z_metres(), to.z_metres()),
    )
    .unwrap_or(from)
}

#[cfg(test)]
#[path = "pose.tests.rs"]
mod tests;
