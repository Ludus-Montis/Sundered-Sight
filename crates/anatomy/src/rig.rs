//! What the poser reads off a body once (spec 0184, 4.2 points 3, 8 to 11): its legs, spine,
//! neck, head and arms by role, their joints and ranges, and where it stands at rest.

use form::{BodyShape, PartId, Pose};
use quantities::spatial::Rotation;

use crate::{
    JointRange, Role, Side,
    balance::{Points, centre, positions},
    balls::core_length,
    joints::Axes,
    tuning::LOOK_SPINE_SHARE,
    vector::{Vector, about, add, length, less, of, scaled, turned},
};

/// A leg: its three parts, its joints, its knee's range and where its ankle stands at rest.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Leg {
    pub(crate) thigh: PartId,
    pub(crate) shin: PartId,
    pub(crate) foot: PartId,
    /// The hip, in the thigh's parent's frame.
    pub(crate) hip: Vector,
    /// The knee, in the thigh's frame.
    pub(crate) knee: Vector,
    /// The ankle, in the shin's frame.
    pub(crate) ankle: Vector,
    /// The knee's axis, in the thigh's frame, and the hip's.
    pub(crate) axis: Vector,
    pub(crate) hip_axis: Vector,
    /// How far the knee bends, least and most, in radians, and the hip.
    pub(crate) bend: (f64, f64),
    pub(crate) hip_bend: (f64, f64),
    /// The ankle at rest, east and north of the pelvis, and its height.
    pub(crate) stance: [f64; 2],
    pub(crate) ankle_height: f64,
    /// The foot's far end at rest, east and north of its ankle: where its toes are.
    pub(crate) toe: [f64; 2],
}

impl Leg {
    /// How far the ankle is from the hip with the knee bent by `bend` radians.
    pub(crate) fn span(&self, bend: f64) -> f64 {
        length(add(self.knee, turned(about(self.axis, bend), self.ankle)))
    }

    /// The hip to ankle at the knee's least bend, and at its most.
    pub(crate) fn longest(&self) -> f64 {
        self.span(self.bend.0)
    }

    pub(crate) fn shortest(&self) -> f64 {
        self.span(self.bend.1)
    }
}

/// A body's parts as the poser moves them.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Rig {
    /// Each part's parent, by index.
    pub(crate) parents: Vec<Option<usize>>,
    /// Left, then right; `None` for a body without two legs, which stands at rest.
    pub(crate) legs: Option<[Leg; 2]>,
    /// The spine's parts above the pelvis, lowest first; the last is the chest.
    pub(crate) spine: Vec<PartId>,
    pub(crate) neck: Option<PartId>,
    pub(crate) head: Option<PartId>,
    pub(crate) arms: [Option<PartId>; 2],
    /// The pelvis's height at rest.
    pub(crate) standing: f64,
    /// How far the head turns on the neck, and the spine for the look, in radians; and how
    /// far the spine twists in all.
    pub(crate) turning: f64,
    pub(crate) spine_turning: f64,
    pub(crate) spine_twist: f64,
    /// How far the head nods, down and up, in radians.
    pub(crate) nodding: (f64, f64),
    /// Each part's joint in its parent's frame, and its masses.
    pub(crate) joints: Vec<Vector>,
    pub(crate) points: Vec<Points>,
    /// Each joint's axes and range, for every joint but the thighs' and shins', which carry
    /// the planted feet; `None` for those and the root.
    pub(crate) limits: Vec<Option<(Axes, JointRange)>>,
    /// Where the centre of mass stands at rest, east and north of the middle of the ankles,
    /// which stand about the capsule's axis: the balance the refinement keeps.
    pub(crate) poise: [f64; 2],
}

const SIDES: [Side; 2] = [Side::Left, Side::Right];

/// A body's parts as a rig is read from them: built or still being built.
pub(crate) struct Parts<'a> {
    pub(crate) shape: &'a BodyShape,
    pub(crate) roles: &'a [Role],
    pub(crate) ranges: &'a [Option<JointRange>],
    pub(crate) bends: &'a [[f64; 3]],
    pub(crate) rest: &'a Pose,
    pub(crate) points: &'a [Points],
}

impl Parts<'_> {
    fn part(&self, role: Role) -> Option<PartId> {
        self.roles.iter().position(|&r| r == role).map(PartId::new)
    }

    fn range_of(&self, part: PartId) -> Option<JointRange> {
        self.ranges.get(part.index()).copied().flatten()
    }

    fn bends_of(&self, part: PartId) -> Vector {
        self.bends
            .get(part.index())
            .copied()
            .unwrap_or([1.0, 0.0, 0.0])
    }
}

fn twist(range: Option<JointRange>) -> f64 {
    range.map_or(0.0, |range| {
        range
            .twist
            .0
            .radians()
            .abs()
            .min(range.twist.1.radians().abs())
    })
}

fn flex(range: Option<JointRange>) -> (f64, f64) {
    range.map_or((0.0, 0.0), |range| {
        (range.flex.0.radians(), range.flex.1.radians())
    })
}

impl Rig {
    /// The rig of a body's `body` parts. Linear in its parts.
    pub(crate) fn of(body: &Parts) -> Rig {
        let parts = body.shape.parts();
        let spine: Vec<PartId> = [Role::Abdomen, Role::LowerChest, Role::UpperChest]
            .into_iter()
            .filter_map(|role| body.part(role))
            .collect();
        let (neck, head) = (body.part(Role::Neck), body.part(Role::Head));
        let range = |part: Option<PartId>| part.and_then(|part| body.range_of(part));
        let (neck_flex, head_flex) = (flex(range(neck)), flex(range(head)));
        let spine_twist: f64 = spine.iter().map(|&part| twist(range(Some(part)))).sum();
        let legs = legs(body);
        let mut rig = Rig {
            parents: parts
                .iter()
                .map(|part| part.parent.map(PartId::index))
                .collect(),
            limits: limits(body, legs.as_ref()),
            legs,
            joints: parts.iter().map(|part| of(part.joint)).collect(),
            points: body.points.to_vec(),
            poise: [0.0; 2],
            turning: twist(range(neck)) + twist(range(head)),
            spine_turning: spine_twist * LOOK_SPINE_SHARE,
            spine_twist,
            nodding: (neck_flex.0 + head_flex.0, neck_flex.1 + head_flex.1),
            spine,
            neck,
            head,
            arms: SIDES.map(|side| body.part(Role::UpperArm(side))),
            standing: body.rest.root().at.z_metres(),
        };
        rig.poise = poise(&rig);
        rig
    }
}

/// The axes and range of every joint the refinement may hold to its range.
fn limits(body: &Parts, legs: Option<&[Leg; 2]>) -> Vec<Option<(Axes, JointRange)>> {
    let carrying: Vec<PartId> = legs
        .into_iter()
        .flatten()
        .flat_map(|leg| [leg.thigh, leg.shin])
        .collect();
    body.shape
        .parts()
        .iter()
        .enumerate()
        .map(|(index, part)| {
            let id = PartId::new(index);
            let along = [part.along.x(), part.along.y(), part.along.z()];
            let axes = Axes::of(along, body.bends_of(id))?;
            (!carrying.contains(&id)).then_some((axes, body.range_of(id)?))
        })
        .collect()
}

/// The centre of mass at rest, east and north of the middle of the ankles.
fn poise(rig: &Rig) -> [f64; 2] {
    let Some(legs) = rig.legs.as_ref() else {
        return [0.0; 2];
    };
    let world = vec![Rotation::IDENTITY; rig.parents.len()];
    let mut at = Vec::new();
    positions(rig, &world, [0.0, 0.0, rig.standing], &mut at);
    let [x, y, _] = centre(&rig.points, at.into_iter().zip(world));
    let [[lx, ly], [rx, ry]] = legs.each_ref().map(|leg| leg.stance);
    [x - f64::midpoint(lx, rx), y - f64::midpoint(ly, ry)]
}

fn legs(body: &Parts) -> Option<[Leg; 2]> {
    let [left, right] = SIDES.map(|side| leg(body, side));
    Some([left?, right?])
}

fn leg(body: &Parts, side: Side) -> Option<Leg> {
    let (thigh, shin, foot) = (
        body.part(Role::Thigh(side))?,
        body.part(Role::Shin(side))?,
        body.part(Role::Foot(side))?,
    );
    let joint = |part: PartId| {
        body.shape
            .parts()
            .get(part.index())
            .map(|part| of(part.joint))
    };
    let placed = body.shape.place(body.rest).ok()?;
    let root = of(body.rest.root().at);
    let (ankle, turn) = (of(placed.get(foot)?.at), placed.get(foot)?.turn);
    let [east, north, _] = less(ankle, root);
    let [_, _, ankle_height] = ankle;
    let part = body.shape.parts().get(foot.index())?;
    let along = [part.along.x(), part.along.y(), part.along.z()];
    let [toe_east, toe_north, _] = turned(turn, scaled(along, core_length(part)));
    Some(Leg {
        thigh,
        shin,
        foot,
        hip: joint(thigh)?,
        knee: joint(shin)?,
        ankle: joint(foot)?,
        axis: body.bends_of(shin),
        hip_axis: body.bends_of(thigh),
        bend: flex(body.range_of(shin)),
        hip_bend: flex(body.range_of(thigh)),
        stance: [east, north],
        ankle_height,
        toe: [toe_east, toe_north],
    })
}
