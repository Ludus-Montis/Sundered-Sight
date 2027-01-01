//! The values a body gives movement (Decision 0184-13): heights from its joints at rest,
//! speeds from its legs' length, strength from their muscle, the turn rate from strength
//! against its resistance to turning, the tuck from its flesh, the capsule from its reach.

use form::{BodyShape, PartId, Pose};
use quantities::spatial::Angle;

use crate::{
    ElementKind, JointRange, Role,
    balance::points,
    pieces::{extent, placed},
    posing::flexed,
    rig::{Parts, Rig},
    sizing::SizedPart,
    tuning::{
        ARM_SWING, GRAVITY, LEAN_MOST, RUNNING_FROUDE, STRENGTH_PER_MUSCLE, TURN, WALKING_FROUDE,
    },
    turns::leaned,
};

/// What a body gives, in metres, newtons and turns a second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Values {
    pub(crate) step_height: f64,
    pub(crate) leg_length: f64,
    pub(crate) mantle_reach: f64,
    pub(crate) tuck: f64,
    pub(crate) capsule_radius: f64,
    pub(crate) strength: f64,
    pub(crate) walking: f64,
    pub(crate) running: f64,
    pub(crate) turn_rate: f64,
}

/// The body being valued: its shape, pieces' kinds, rest pose, sized parts and ranges.
pub(crate) struct Valued<'a> {
    pub(crate) shape: &'a BodyShape,
    pub(crate) kinds: &'a [Vec<ElementKind>],
    pub(crate) rest: &'a Pose,
    pub(crate) parts: &'a [SizedPart],
    pub(crate) ranges: &'a [Option<JointRange>],
}

impl Valued<'_> {
    fn id(&self, role: Role) -> Option<PartId> {
        self.parts
            .iter()
            .position(|part| part.role == role)
            .map(PartId::new)
    }

    /// How high `role`'s joint is at rest.
    fn height_of(&self, role: Role) -> f64 {
        let (Some(id), Ok(placed)) = (self.id(role), self.shape.place(self.rest)) else {
            return 0.0;
        };
        placed.get(id).map_or(0.0, |at| at.at.z_metres())
    }

    /// The rest pose with each `role` of `roles` bent by `flex` degrees, or its range's most.
    fn bent(&self, pose: &Pose, roles: &[Role], flex: Option<f64>) -> Pose {
        roles.iter().fold(pose.clone(), |pose, &role| {
            let Some(id) = self.id(role) else { return pose };
            let most = self
                .ranges
                .get(id.index())
                .and_then(|range| *range)
                .map_or(0.0, |range| range.flex.1.degrees());
            let bends = self
                .parts
                .get(id.index())
                .map_or([1.0, 0.0, 0.0], |part| part.bends_about);
            let angle = flex.map_or(most, |flex| flex.min(most));
            flexed(
                &pose,
                id,
                bends,
                Angle::from_degrees(angle).unwrap_or(Angle::ZERO),
            )
        })
    }

    fn reach(&self, pose: &Pose) -> f64 {
        placed(self.shape, self.kinds, pose).map_or(0.0, |pieces| extent(&pieces).radius.metres())
    }

    /// How far the tuck lifts the left ankle: knees to their most, thighs up by half as much
    /// (no more than their own range), so the shins fold back under the body and a knee that
    /// bends further always lifts the feet further.
    fn tuck(&self) -> f64 {
        use crate::Side::{Left, Right};
        let knees = [Role::Shin(Left), Role::Shin(Right)];
        let bend = self
            .id(Role::Shin(Left))
            .and_then(|id| self.ranges.get(id.index()).copied().flatten())
            .map_or(0.0, |range| range.flex.1.degrees());
        let thighs = self.bent(
            self.rest,
            &[Role::Thigh(Left), Role::Thigh(Right)],
            Some(bend / 2.0),
        );
        let tucked = self.bent(&thighs, &knees, None);
        let ankle = |pose: &Pose| {
            let placed = self.shape.place(pose).ok();
            self.id(Role::Foot(Left))
                .and_then(|id| placed.and_then(|placed| placed.get(id)))
                .map_or(0.0, |at| at.at.z_metres())
        };
        (ankle(&tucked) - ankle(self.rest)).max(0.0)
    }

    /// The radius that holds the standing figure leaned its most each way, or not at all, with
    /// its arms hanging or swung either way (spec 0184, 4.2 point 5): fifteen poses, each
    /// placed once per body.
    fn capsule_radius(&self) -> f64 {
        let roles: Vec<Role> = self.parts.iter().map(|part| part.role).collect();
        let bends: Vec<[f64; 3]> = self.parts.iter().map(|part| part.bends_about).collect();
        let rig = Rig::of(&Parts {
            shape: self.shape,
            roles: &roles,
            ranges: self.ranges,
            bends: &bends,
            rest: self.rest,
            points: &points(self.parts),
        });
        let most = LEAN_MOST.to_radians();
        let leans = [
            [0.0, 0.0],
            [most, 0.0],
            [-most, 0.0],
            [0.0, most],
            [0.0, -most],
        ];
        let swing = ARM_SWING.to_radians();
        leans
            .into_iter()
            .flat_map(|lean| [0.0, swing, -swing].map(|swing| (lean, swing)))
            .map(|(lean, swing)| self.reach(&leaned(&rig, lean, swing)))
            .fold(0.0, f64::max)
    }

    /// Resistance to turning about the upright through the feet, kg·m².
    fn resistance(&self) -> f64 {
        let Ok(placed) = self.shape.place(self.rest) else {
            return 0.0;
        };
        placed
            .iter()
            .zip(self.parts)
            .map(|((_, at), part)| {
                let [ax, ay, az] = part.along.map(|a| a * part.length / 2.0);
                let middle = at.turn.apply(
                    quantities::spatial::WorldDisplacement::from_metres(ax, ay, az)
                        .unwrap_or(quantities::spatial::WorldDisplacement::ZERO),
                );
                let (x, y) = (
                    at.at.x_metres() + middle.x_metres(),
                    at.at.y_metres() + middle.y_metres(),
                );
                let mass = part.mass + part.elements.iter().map(|e| e.mass).sum::<f64>();
                mass * (x * x + y * y + part.width * part.width / 2.0)
            })
            .sum()
    }

    /// Every value, muscle of quality `quality`.
    pub(crate) fn values(&self, quality: f64) -> Values {
        let leg_muscle: f64 = self
            .parts
            .iter()
            .filter(|part| part.role.is_leg())
            .map(|part| part.muscle + part.elements.iter().map(|e| e.muscle).sum::<f64>())
            .sum();
        let strength = leg_muscle * quality * STRENGTH_PER_MUSCLE;
        let leg_length = self.height_of(Role::Thigh(crate::Side::Left));
        let resistance = self.resistance().max(f64::MIN_POSITIVE);
        Values {
            step_height: self.height_of(Role::Shin(crate::Side::Left)),
            leg_length,
            mantle_reach: self.height_of(Role::UpperChest),
            tuck: self.tuck(),
            capsule_radius: self.capsule_radius(),
            strength,
            walking: (WALKING_FROUDE * GRAVITY * leg_length).sqrt(),
            running: (RUNNING_FROUDE * GRAVITY * leg_length).sqrt(),
            turn_rate: TURN * strength / resistance,
        }
    }
}
