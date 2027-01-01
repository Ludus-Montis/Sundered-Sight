//! A body's shape and pose as plain data (spec 0184, 4.2; Decision 0184-15 point 3): its parts
//! on their joint tree, each with a core shape and surface elements, and a pose, where its root
//! is and how each other part is turned at its joint. `anatomy` makes them; the senses,
//! perception, the view and the client carry them without its rules.

mod body_part;
mod body_shape;
mod body_shape_error;
mod part_id;
mod placement;
mod placements;
mod pose;
mod pose_error;
mod shape;

pub use body_part::{BodyPart, Element};
pub use body_shape::BodyShape;
pub use body_shape_error::BodyShapeError;
pub use part_id::PartId;
pub use placement::Placement;
pub use placements::Placements;
pub use pose::Pose;
pub use pose_error::PoseError;
pub use shape::Shape;

use quantities::spatial::WorldDisplacement;

/// `a` and `b` together. Displacements of a body are metres, so their sum is finite; were it
/// not, `a` is kept rather than a broken value.
fn sum(a: WorldDisplacement, b: WorldDisplacement) -> WorldDisplacement {
    WorldDisplacement::from_metres(
        a.x_metres() + b.x_metres(),
        a.y_metres() + b.y_metres(),
        a.z_metres() + b.z_metres(),
    )
    .unwrap_or(a)
}
