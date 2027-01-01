use std::sync::Arc;

use form::{BodyShape, BodyShapeError, PartId, Pose};
use quantities::{
    motion::{Force, Mass, Speed, TurnRate},
    spatial::{Angle, WorldDisplacement, WorldDistance},
};

use crate::{
    BuildError, ElementKind, Extent, Piece, Role,
    balance::{Points, centre},
    joints::Axes,
    pieces::{extent, may_meet, overlapping, placed},
    posing::flexed,
    rig::{Parts, Rig},
    values::Values,
    vector::{displacement, of},
};

/// A joint's range about its three axes, each the least and most it turns: its plan's limits,
/// the most it bends narrowed where its flesh meets (Decision 0184-12 point 5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JointRange {
    /// About its bending axis.
    pub flex: (Angle, Angle),
    /// Side to side.
    pub side: (Angle, Angle),
    /// Twisting.
    pub twist: (Angle, Angle),
}

/// A body (Decisions 0184-9 to 0184-13): a plan built at a height, a mass and its sliders; its
/// shape, parts' masses, joints' ranges, rest pose, and the values it gives movement.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub(crate) shape: Arc<BodyShape>,
    pub(crate) roles: Vec<Role>,
    pub(crate) kinds: Vec<Vec<ElementKind>>,
    pub(crate) masses: Vec<Mass>,
    pub(crate) bends: Vec<[f64; 3]>,
    pub(crate) axes: Vec<Option<Axes>>,
    pub(crate) points: Vec<Points>,
    pub(crate) ranges: Vec<Option<JointRange>>,
    pub(crate) rest: Pose,
    pub(crate) height: WorldDistance,
    pub(crate) mass: Mass,
    pub(crate) values: Values,
    pub(crate) moves: Moves,
}

/// What its legs give, checked once when it is built.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Moves {
    pub(crate) strength: Force,
    pub(crate) walking: Speed,
    pub(crate) running: Speed,
    pub(crate) turn_rate: TurnRate,
}

impl Moves {
    pub(crate) fn of(values: &Values) -> Result<Moves, BuildError> {
        Ok(Moves {
            strength: Force::from_newtons(values.strength).map_err(|_| BuildError::Unworkable)?,
            walking: Speed::from_metres_per_second(values.walking)
                .map_err(|_| BuildError::Unworkable)?,
            running: Speed::from_metres_per_second(values.running)
                .map_err(|_| BuildError::Unworkable)?,
            turn_rate: TurnRate::from_turns_per_second(values.turn_rate)
                .map_err(|_| BuildError::Unworkable)?,
        })
    }
}

fn metres(value: f64) -> WorldDistance {
    WorldDistance::from_metres(value.max(0.0)).unwrap_or(WorldDistance::ZERO)
}

impl Body {
    /// Its shape: its parts and elements on their joint tree, and its eyes.
    pub fn shape(&self) -> &Arc<BodyShape> {
        &self.shape
    }

    /// The part with `role`, if it has one.
    pub fn part(&self, role: Role) -> Option<PartId> {
        self.roles.iter().position(|&r| r == role).map(PartId::new)
    }

    /// Its whole mass.
    pub fn mass(&self) -> Mass {
        self.mass
    }

    /// `part`'s mass, its elements' included.
    pub fn mass_of(&self, part: PartId) -> Option<Mass> {
        self.masses.get(part.index()).copied()
    }

    /// `part`'s joint's range; `None` for the root or a part it hasn't.
    pub fn range_of(&self, part: PartId) -> Option<JointRange> {
        self.ranges.get(part.index()).copied().flatten()
    }

    /// Standing at rest, its soles at 0.
    pub fn rest(&self) -> Pose {
        self.rest.clone()
    }

    /// `pose` with `part`'s joint bent by `flex` about its axis, in place of its turn.
    pub fn flexed(&self, pose: &Pose, part: PartId, flex: Angle) -> Pose {
        let bends = self
            .bends
            .get(part.index())
            .copied()
            .unwrap_or([1.0, 0.0, 0.0]);
        flexed(pose, part, bends, flex)
    }

    /// Its parts as the poser moves them.
    pub(crate) fn rig(&self) -> Rig {
        Rig::of(&Parts {
            shape: &self.shape,
            roles: &self.roles,
            ranges: &self.ranges,
            bends: &self.bends,
            rest: &self.rest,
            points: &self.points,
        })
    }

    /// How far it reaches in `pose`.
    ///
    /// # Errors
    /// - [`BodyShapeError::PoseDoesNotFit`] for a pose of another body.
    pub fn extent(&self, pose: &Pose) -> Result<Extent, BodyShapeError> {
        Ok(extent(&placed(&self.shape, &self.kinds, pose)?))
    }

    /// How far `parts`, with their elements, reach in `pose`: the trunk and arms, say, which
    /// stay in the capsule while the legs stride out of it (spec 0184, 4.2 point 5).
    ///
    /// # Errors
    /// - [`BodyShapeError::PoseDoesNotFit`] for a pose of another body.
    pub fn extent_of(&self, pose: &Pose, parts: &[PartId]) -> Result<Extent, BodyShapeError> {
        let mut pieces = placed(&self.shape, &self.kinds, pose)?;
        pieces.retain(|piece| parts.contains(&piece.piece.part));
        Ok(extent(&pieces))
    }

    /// The joints turned past their range in `pose`, flex, side or twist.
    ///
    /// # Errors
    /// - [`BodyShapeError::PoseDoesNotFit`] for a pose of another body.
    pub fn out_of_range(&self, pose: &Pose) -> Result<Vec<PartId>, BodyShapeError> {
        self.shape.place(pose)?;
        Ok((1..self.roles.len())
            .map(PartId::new)
            .filter(|&part| {
                let axes = self.axes.get(part.index()).copied().flatten();
                match (axes, self.range_of(part), pose.turn(part)) {
                    (Some(axes), Some(range), Some(turn)) => !axes.holds(turn, &range),
                    _ => false,
                }
            })
            .collect())
    }

    /// Its centre of mass in `pose`, from its feet.
    ///
    /// # Errors
    /// - [`BodyShapeError::PoseDoesNotFit`] for a pose of another body.
    pub fn centre_of_mass(&self, pose: &Pose) -> Result<WorldDisplacement, BodyShapeError> {
        let placed = self.shape.place(pose)?;
        let at = placed.iter().map(|(_, at)| (of(at.at), at.turn));
        Ok(displacement(centre(&self.points, at)))
    }

    /// The pieces that overlap in `pose`, neighbours' cores excepted (want 8).
    ///
    /// # Errors
    /// - [`BodyShapeError::PoseDoesNotFit`] for a pose of another body.
    pub fn overlaps(&self, pose: &Pose) -> Result<Vec<(Piece, Piece)>, BodyShapeError> {
        let pieces = placed(&self.shape, &self.kinds, pose)?;
        Ok(overlapping(&self.shape, &pieces, |one, other| {
            may_meet(&self.shape, one, other)
        }))
    }

    /// Its standing height.
    pub fn height(&self) -> WorldDistance {
        self.height
    }

    /// The radius of the capsule that holds it standing, its arms swung (spec 0184, 4.2 point 5).
    pub fn capsule_radius(&self) -> WorldDistance {
        metres(self.values.capsule_radius)
    }

    /// The most it steps up: its knee's height.
    pub fn step_height(&self) -> WorldDistance {
        metres(self.values.step_height)
    }

    /// Its legs: its hip's height.
    pub fn leg_length(&self) -> WorldDistance {
        metres(self.values.leg_length)
    }

    /// How far its tuck lifts its feet.
    pub fn tuck(&self) -> WorldDistance {
        metres(self.values.tuck)
    }

    /// How far above its feet it catches a ledge: its upper chest's height.
    pub fn mantle_reach(&self) -> WorldDistance {
        metres(self.values.mantle_reach)
    }

    /// How hard its legs push.
    pub fn strength(&self) -> Force {
        self.moves.strength
    }

    /// How fast it walks.
    pub fn walking_speed(&self) -> Speed {
        self.moves.walking
    }

    /// How fast it runs.
    pub fn running_speed(&self) -> Speed {
        self.moves.running
    }

    /// How fast it turns.
    pub fn turn_rate(&self) -> TurnRate {
        self.moves.turn_rate
    }
}
