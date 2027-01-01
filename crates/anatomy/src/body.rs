use std::sync::Arc;

use form::{BodyShape, BodyShapeError, PartId, Pose};
use quantities::{
    motion::{Force, Mass, Speed, TurnRate},
    spatial::{Angle, WorldDistance},
};

use crate::{
    Build, BuildError, ElementKind, Extent, Piece, Plan, Role,
    assemble::{rest, scaled, shape},
    flesh::range,
    pieces::{extent, may_meet, overlapping, placed},
    posing::flexed,
    rig::{Parts, Rig},
    sizing::{SizedPart, check_sliders, sized},
    values::{Valued, Values},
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
    shape: Arc<BodyShape>,
    roles: Vec<Role>,
    kinds: Vec<Vec<ElementKind>>,
    masses: Vec<Mass>,
    bends: Vec<[f64; 3]>,
    ranges: Vec<Option<JointRange>>,
    rest: Pose,
    height: WorldDistance,
    mass: Mass,
    values: Values,
    moves: Moves,
}

/// What its legs give, checked once when it is built.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Moves {
    strength: Force,
    walking: Speed,
    running: Speed,
    turn_rate: TurnRate,
}

impl Moves {
    fn of(values: &Values) -> Result<Moves, BuildError> {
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

impl Plan {
    /// A body of this plan, built as `build` says.
    ///
    /// # Errors
    /// - [`BuildError::OutOfRange`] if a slider is outside its range.
    /// - [`BuildError::Unworkable`] if the sized parts make no body that stands.
    pub fn build(&self, build: &Build) -> Result<Body, BuildError> {
        check_sliders(self, build)?;
        let raw = sized(self, build);
        let (parts, root) = standing(&raw, build.height.metres()).ok_or(BuildError::Unworkable)?;
        let shape = shape(&parts).ok_or(BuildError::Unworkable)?;
        let kinds: Vec<Vec<ElementKind>> = parts
            .iter()
            .map(|part| part.elements.iter().map(|e| e.kind).collect())
            .collect();
        let rest = rest(parts.len(), root);
        let ranges = ranges(&shape, &kinds, &rest, &parts);
        let values = Valued {
            shape: &shape,
            kinds: &kinds,
            rest: &rest,
            parts: &parts,
            ranges: &ranges,
        }
        .values(build.value(crate::Slider::MuscleQuality));
        Ok(Body {
            moves: Moves::of(&values)?,
            masses: masses(&parts)?,
            roles: parts.iter().map(|part| part.role).collect(),
            bends: parts.iter().map(|part| part.bends_about).collect(),
            shape: Arc::new(shape),
            kinds,
            ranges,
            rest,
            height: build.height,
            mass: build.mass,
            values,
        })
    }
}

/// `raw` scaled so the body stands its height exactly, soles at 0, and its root's height.
fn standing(raw: &[SizedPart], height: f64) -> Option<(Vec<SizedPart>, f64)> {
    let trial = shape(raw)?;
    let kinds: Vec<Vec<ElementKind>> = raw
        .iter()
        .map(|part| part.elements.iter().map(|e| e.kind).collect())
        .collect();
    let reach = extent(&placed(&trial, &kinds, &rest(raw.len(), 0.0)).ok()?);
    let (low, high) = (reach.lowest.z_metres(), reach.highest.z_metres());
    let by = height / (high - low);
    by.is_finite().then(|| (scaled(raw, by), -low * by))
}

fn ranges(
    shape: &BodyShape,
    kinds: &[Vec<ElementKind>],
    rest: &Pose,
    parts: &[SizedPart],
) -> Vec<Option<JointRange>> {
    parts
        .iter()
        .enumerate()
        .map(|(index, part)| {
            part.parent.map(|_| {
                let joint = (part.limits, part.limited, part.bends_about);
                range(shape, kinds, rest, PartId::new(index), joint)
            })
        })
        .collect()
}

fn masses(parts: &[SizedPart]) -> Result<Vec<Mass>, BuildError> {
    parts
        .iter()
        .map(|part| {
            let kilograms = part.mass + part.elements.iter().map(|e| e.mass).sum::<f64>();
            Mass::from_kilograms(kilograms).map_err(|_| BuildError::Unworkable)
        })
        .collect()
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
