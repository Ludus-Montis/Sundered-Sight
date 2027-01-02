use super::{BodyPart, BodyShapeError, PartId, Placement, Placements, Pose, sum};
use quantities::spatial::WorldDisplacement;

/// A body's shape (spec 0184, 4.2): its parts on their joint tree, one root first and every
/// parent before its child, and where its eyes are, if it has any. Any number of parts, so a
/// tail or a tentacle is a chain of them.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyShape {
    parts: Vec<BodyPart>,
    eyes: Option<(PartId, WorldDisplacement)>,
}

impl BodyShape {
    /// A shape of `parts`, in order.
    ///
    /// # Errors
    /// - [`BodyShapeError::Empty`] if there are none.
    /// - [`BodyShapeError::RootNotFirst`] if the first hangs from another.
    /// - [`BodyShapeError::TwoRoots`] naming a later part that hangs from nothing.
    /// - [`BodyShapeError::ParentNotBefore`] naming a part whose parent doesn't come before it.
    pub fn new(parts: Vec<BodyPart>) -> Result<BodyShape, BodyShapeError> {
        let Some(first) = parts.first() else {
            return Err(BodyShapeError::Empty);
        };
        if first.parent.is_some() {
            return Err(BodyShapeError::RootNotFirst);
        }
        for (index, part) in parts.iter().enumerate().skip(1) {
            match part.parent {
                None => return Err(BodyShapeError::TwoRoots(PartId::new(index))),
                Some(parent) if parent.index() >= index => {
                    return Err(BodyShapeError::ParentNotBefore(PartId::new(index)));
                }
                Some(_) => {}
            }
        }
        Ok(BodyShape { parts, eyes: None })
    }

    /// This shape, seeing from `at` on `part`, in the part's frame from its joint.
    ///
    /// # Errors
    /// - [`BodyShapeError::NoSuchPart`] if the shape has no such part.
    pub fn seeing_from(
        self,
        part: PartId,
        at: WorldDisplacement,
    ) -> Result<BodyShape, BodyShapeError> {
        if part.index() >= self.parts.len() {
            return Err(BodyShapeError::NoSuchPart(part));
        }
        Ok(BodyShape {
            eyes: Some((part, at)),
            ..self
        })
    }

    /// Its parts, in order.
    pub fn parts(&self) -> &[BodyPart] {
        &self.parts
    }

    /// Where its eyes are, on which part, if it has any.
    pub fn eyes(&self) -> Option<(PartId, WorldDisplacement)> {
        self.eyes
    }

    /// Where each part is in `pose`, from the feet: each hangs from its parent's placement at
    /// its joint, turned by its own turn and then its parent's. Linear in the parts; allocates
    /// one list of them each call.
    ///
    /// # Errors
    /// - [`BodyShapeError::PoseDoesNotFit`] if the pose hasn't one turn for each part after
    ///   the root.
    /// - [`BodyShapeError::ParentNotBefore`] never, as `new` checks; it stands for a broken
    ///   shape rather than a part placed wrongly.
    pub fn place(&self, pose: &Pose) -> Result<Placements, BodyShapeError> {
        let turns = pose.turns();
        if turns.len() + 1 != self.parts.len() {
            return Err(BodyShapeError::PoseDoesNotFit {
                turns: turns.len(),
                parts: self.parts.len(),
            });
        }
        let mut placed = Vec::with_capacity(self.parts.len());
        placed.push(pose.root());
        for (index, (part, &turn)) in self.parts.iter().skip(1).zip(turns).enumerate() {
            // `new` gives every part after the root a parent before it, so this never fails; if
            // it did, a broken shape would be an error, not a part placed at the root.
            let parent = part
                .parent
                .and_then(|parent| placed.get(parent.index()).copied())
                .ok_or(BodyShapeError::ParentNotBefore(PartId::new(index + 1)))?;
            placed.push(Placement {
                at: sum(parent.at, parent.turn.apply(part.joint)),
                turn: turn.then(parent.turn),
            });
        }
        Ok(Placements::new(placed))
    }
}
