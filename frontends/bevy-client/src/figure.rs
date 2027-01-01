//! The character's body drawn from its belief (spec 0184, 4.2; Decision 0184-14): one simple
//! shape per part and per surface element, placed by the latest pose the session sent, and
//! first person at its shape's eyes.

use std::sync::Arc;

use bevy::{
    math::{Mat3, Quat, Vec3},
    prelude::{Component, ConicalFrustum, Cuboid, Entity, Mesh, Sphere, Transform},
};
use form::{BodyShape, Pose, Shape};
use quantities::spatial::{Direction, Rotation, WorldDisplacement, WorldPosition};

use crate::axes::bevy_axes;

/// What one piece of a figure is, in its part's frame and Bevy's axes, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PieceShape {
    /// A part's core as a cone from its joint along `along`, narrowing as it goes.
    RoundCone {
        length: f32,
        start_radius: f32,
        end_radius: f32,
        along: Vec3,
    },
    /// A part's core as a box from its joint along `along`, by its half extents.
    RoundBox { half_extents: Vec3, along: Vec3 },
    /// A surface element, round its centre.
    Ellipsoid { radii: Vec3 },
}

/// One piece of a figure: its shape, where it is (a core at its part's joint, an element at
/// its centre) and how it is turned, in Bevy's axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Piece {
    pub(crate) shape: PieceShape,
    pub(crate) at: Vec3,
    pub(crate) turn: Quat,
}

/// The character's figure: its shape, and the entity drawn for each of its pieces, in order.
#[derive(Component)]
pub(crate) struct Figure {
    pub(crate) shape: Arc<BodyShape>,
    pub(crate) pieces: Vec<Entity>,
}

/// Marks an entity drawn for one piece of a figure.
#[derive(Component)]
pub(crate) struct FigurePiece;

/// Where the figure's eyes are from its feet, in Bevy's axes, after its last pose; `None` for a
/// shape without eyes.
#[derive(Component, Default)]
pub(crate) struct Eyes(pub(crate) Option<Vec3>);

fn vector(displacement: WorldDisplacement) -> Vec3 {
    let metres = |value: f64| value as f32;
    Vec3::from(bevy_axes([
        metres(displacement.x_metres()),
        metres(displacement.y_metres()),
        metres(displacement.z_metres()),
    ]))
}

fn way(direction: Direction) -> Vec3 {
    let component = |value: f64| value as f32;
    Vec3::from(bevy_axes([
        component(direction.x()),
        component(direction.y()),
        component(direction.z()),
    ]))
}

fn place(feet: WorldPosition, from_feet: WorldDisplacement) -> Vec3 {
    let metres = |value: f64| value as f32;
    let [x, y, z] = bevy_axes([
        metres(feet.x.metres() + from_feet.x_metres()),
        metres(feet.y.metres() + from_feet.y_metres()),
        metres(feet.z.metres() + from_feet.z_metres()),
    ]);
    Vec3::new(x, y, z)
}

/// `turn` in Bevy's axes: the world's turn seen through the change of axes.
fn quat(turn: Rotation) -> Quat {
    let column = |bevy: Vec3| {
        let world = WorldDisplacement::from_metres(
            f64::from(bevy.x),
            f64::from(-bevy.z),
            f64::from(bevy.y),
        )
        .unwrap_or(WorldDisplacement::ZERO);
        vector(turn.apply(world))
    };
    Quat::from_mat3(&Mat3::from_cols(
        column(Vec3::X),
        column(Vec3::Y),
        column(Vec3::Z),
    ))
    .normalize()
}

/// Half extents given along the world's axes, as magnitudes along Bevy's.
fn extents([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, z, y)
}

fn core(shape: Shape, along: Vec3) -> PieceShape {
    let metres = |distance: quantities::spatial::WorldDistance| distance.metres() as f32;
    match shape {
        Shape::RoundCone {
            length,
            start_radius,
            end_radius,
        } => PieceShape::RoundCone {
            length: metres(length),
            start_radius: metres(start_radius),
            end_radius: metres(end_radius),
            along,
        },
        Shape::RoundBox { half_extents, .. } => PieceShape::RoundBox {
            half_extents: extents(half_extents.map(metres)),
            along,
        },
        Shape::Ellipsoid { radii } => PieceShape::Ellipsoid {
            radii: extents(radii.map(metres)),
        },
    }
}

/// The world's origin: a figure placed from its own feet.
pub(crate) fn origin() -> WorldPosition {
    let zero = quantities::spatial::WorldCoordinate::from_metres(0.0)
        .unwrap_or_else(|_| unreachable!("zero is a coordinate"));
    WorldPosition::new(zero, zero, zero)
}

/// Every piece of `shape` posed as `pose`, its feet at `feet`: part by part, each core then
/// its elements. None for a pose of another body.
///
/// Cost: linear in the parts and elements; allocates the list.
pub(crate) fn pieces(feet: WorldPosition, shape: &BodyShape, pose: &Pose) -> Vec<Piece> {
    let Ok(placed) = shape.place(pose) else {
        return Vec::new();
    };
    let mut pieces = Vec::new();
    for ((_, placement), part) in placed.iter().zip(shape.parts()) {
        pieces.push(Piece {
            shape: core(part.core, way(part.along)),
            at: place(feet, placement.at),
            turn: quat(placement.turn),
        });
        for element in &part.elements {
            let at = place(feet, placement.at) + vector(placement.turn.apply(element.at));
            pieces.push(Piece {
                shape: core(element.shape, Vec3::Y),
                at,
                turn: quat(element.turn.then(placement.turn)),
            });
        }
    }
    pieces
}

/// Where `shape`'s eyes are, posed as `pose` with its feet at `feet`, in Bevy's axes: first
/// person sits there. `None` for a shape without eyes, or a pose of another body.
pub(crate) fn eyes(feet: WorldPosition, shape: &BodyShape, pose: &Pose) -> Option<Vec3> {
    let (part, offset) = shape.eyes()?;
    let placed = shape.place(pose).ok()?;
    let placement = placed.get(part)?;
    Some(place(feet, placement.at) + vector(placement.turn.apply(offset)))
}

impl Piece {
    /// Where its mesh stands: a core's centre along its part from the joint, an element's at
    /// its centre; turned with its part, and an ellipsoid's sphere stretched to its radii.
    pub(crate) fn transform(&self) -> Transform {
        let (offset, align, scale) = match self.shape {
            PieceShape::RoundCone { length, along, .. } => (
                along * (length / 2.0),
                Quat::from_rotation_arc(Vec3::Y, along.try_normalize().unwrap_or(Vec3::Y)),
                Vec3::ONE,
            ),
            PieceShape::RoundBox {
                half_extents,
                along,
            } => (
                along * along.abs().dot(half_extents),
                Quat::IDENTITY,
                Vec3::ONE,
            ),
            PieceShape::Ellipsoid { radii } => (Vec3::ZERO, Quat::IDENTITY, radii),
        };
        Transform {
            translation: self.at + self.turn * offset,
            rotation: self.turn * align,
            scale,
        }
    }

    /// Its mesh, in its own frame: a cone upright from its start, a box, or a unit sphere that
    /// its transform stretches.
    pub(crate) fn mesh(&self) -> Mesh {
        match self.shape {
            PieceShape::RoundCone {
                length,
                start_radius,
                end_radius,
                ..
            } => Mesh::from(ConicalFrustum {
                radius_top: end_radius,
                radius_bottom: start_radius,
                height: length,
            }),
            PieceShape::RoundBox { half_extents, .. } => Mesh::from(Cuboid {
                half_size: half_extents,
            }),
            PieceShape::Ellipsoid { .. } => Mesh::from(Sphere::new(1.0)),
        }
    }
}

#[cfg(test)]
#[path = "figure.tests.rs"]
mod tests;
