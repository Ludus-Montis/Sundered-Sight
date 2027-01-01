//! A placed body's pieces, each a core or an element as balls, and what they say together: which
//! overlap (want 8; Decision 0184-12 point 5) and how far the body reaches.

use form::{BodyShape, BodyShapeError, PartId, Pose};
use quantities::spatial::{WorldDisplacement, WorldDistance};

use crate::{
    ElementKind,
    balls::{Ball, core_balls, element_balls, overlap},
};

/// How far two shapes may press into each other before they overlap: a millimetre.
pub(crate) const TOLERANCE: f64 = 0.001;

/// A core or an element of a body, by its part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Piece {
    /// The part it is, or is fixed to.
    pub part: PartId,
    /// Which element, or `None` for the part's core.
    pub element: Option<ElementKind>,
}

/// How far a body reaches in a pose, from its feet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extent {
    /// Its lowest point.
    pub lowest: WorldDisplacement,
    /// Its highest point.
    pub highest: WorldDisplacement,
    /// How far it reaches from the upright through its feet.
    pub radius: WorldDistance,
}

/// A piece with its balls.
pub(crate) struct Placed {
    pub(crate) piece: Piece,
    pub(crate) balls: Vec<Ball>,
}

/// Every piece of `shape` in `pose`, cores before their elements, part by part. Linear in the
/// pieces; allocates their balls.
pub(crate) fn placed(
    shape: &BodyShape,
    kinds: &[Vec<ElementKind>],
    pose: &Pose,
) -> Result<Vec<Placed>, BodyShapeError> {
    let placements = shape.place(pose)?;
    let mut pieces = Vec::new();
    for ((id, placement), (part, kinds)) in placements.iter().zip(shape.parts().iter().zip(kinds)) {
        pieces.push(Placed {
            piece: Piece {
                part: id,
                element: None,
            },
            balls: core_balls(part, placement),
        });
        for (element, &kind) in part.elements.iter().zip(kinds) {
            pieces.push(Placed {
                piece: Piece {
                    part: id,
                    element: Some(kind),
                },
                balls: element_balls(element, placement),
            });
        }
    }
    Ok(pieces)
}

/// Whether two pieces may meet: never a part with itself or its own elements, nor neighbouring
/// parts' cores, which meet at their joint.
pub(crate) fn may_meet(shape: &BodyShape, one: Piece, other: Piece) -> bool {
    if one.part == other.part {
        return false;
    }
    let parent = |part: PartId| shape.parts().get(part.index()).and_then(|p| p.parent);
    let neighbours = parent(one.part) == Some(other.part) || parent(other.part) == Some(one.part);
    !(neighbours && one.element.is_none() && other.element.is_none())
}

/// The pairs of pieces that overlap, of those `counts` allows. Quadratic in the pieces (a body
/// is a few dozen) and in their balls.
pub(crate) fn overlapping(
    shape: &BodyShape,
    pieces: &[Placed],
    counts: impl Fn(Piece, Piece) -> bool,
) -> Vec<(Piece, Piece)> {
    let mut found = Vec::new();
    for (index, one) in pieces.iter().enumerate() {
        for other in pieces.iter().skip(index + 1) {
            let pair = (one.piece, other.piece);
            if may_meet(shape, pair.0, pair.1)
                && counts(pair.0, pair.1)
                && overlap(&one.balls, &other.balls, TOLERANCE)
            {
                found.push(pair);
            }
        }
    }
    found
}

/// How far `pieces` reach.
pub(crate) fn extent(pieces: &[Placed]) -> Extent {
    let balls = pieces.iter().flat_map(|piece| &piece.balls);
    let (mut low, mut high, mut reach) = (([0.0; 3], f64::MAX), ([0.0; 3], f64::MIN), 0.0_f64);
    for ball in balls {
        let [x, y, z] = ball.centre;
        let (bottom, top) = (z - ball.radius, z + ball.radius);
        if bottom < low.1 {
            low = ([x, y, bottom], bottom);
        }
        if top > high.1 {
            high = ([x, y, top], top);
        }
        reach = reach.max(x.hypot(y) + ball.radius);
    }
    let point = |[x, y, z]: [f64; 3]| {
        WorldDisplacement::from_metres(x, y, z).unwrap_or(WorldDisplacement::ZERO)
    };
    Extent {
        lowest: point(low.0),
        highest: point(high.0),
        radius: WorldDistance::from_metres(reach).unwrap_or(WorldDistance::ZERO),
    }
}
