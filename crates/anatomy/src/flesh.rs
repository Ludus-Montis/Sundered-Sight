//! Flesh limits a joint (Decision 0184-12 point 5): a joint marked as limited by flesh bends
//! only until what hangs below it meets the rest of the body.

use form::{BodyShape, PartId, Pose};
use quantities::spatial::Angle;

use crate::{
    ElementKind, JointRange, Limited,
    pieces::{overlapping, placed},
    posing::flexed,
    tuning::FLESH_STEP,
};

/// How finely a flesh limit is narrowed, in degrees.
const PRECISION: f64 = 0.01;

fn degrees(value: f64) -> Angle {
    Angle::from_degrees(value).unwrap_or(Angle::ZERO)
}

/// Whether `part` hangs below `joint`, or is it.
fn below(shape: &BodyShape, joint: PartId, part: PartId) -> bool {
    let mut at = Some(part);
    while let Some(current) = at {
        if current == joint {
            return true;
        }
        at = shape.parts().get(current.index()).and_then(|p| p.parent);
    }
    false
}

/// Whether bending `joint` by `flex` from `rest` presses what hangs below it into the rest.
fn meets(
    shape: &BodyShape,
    kinds: &[Vec<ElementKind>],
    rest: &Pose,
    bends: [f64; 3],
    joint: PartId,
    flex: f64,
) -> bool {
    let pose = flexed(rest, joint, bends, degrees(flex));
    let Ok(pieces) = placed(shape, kinds, &pose) else {
        return true;
    };
    !overlapping(shape, &pieces, |one, other| {
        below(shape, joint, one.part) != below(shape, joint, other.part)
    })
    .is_empty()
}

/// `joint`'s range: its limits, the most it bends narrowed where its flesh meets. Searched in
/// `FLESH_STEP`s, then halved to `PRECISION`: a few hundred placings, once per body.
pub(crate) fn range(
    shape: &BodyShape,
    kinds: &[Vec<ElementKind>],
    rest: &Pose,
    joint: PartId,
    (limits, limited, bends): (crate::JointLimits, Limited, [f64; 3]),
) -> JointRange {
    let (least, mut most) = limits.flex;
    if limited == Limited::Flesh {
        let mut clear = least.max(0.0);
        while clear < most {
            let next = (clear + FLESH_STEP).min(most);
            if meets(shape, kinds, rest, bends, joint, next) {
                let mut touching = next;
                while touching - clear > PRECISION {
                    let middle = f64::midpoint(clear, touching);
                    if meets(shape, kinds, rest, bends, joint, middle) {
                        touching = middle;
                    } else {
                        clear = middle;
                    }
                }
                most = clear;
                break;
            }
            clear = next;
        }
    }
    JointRange {
        flex: (degrees(least), degrees(most)),
        side: (degrees(limits.side.0), degrees(limits.side.1)),
        twist: (degrees(limits.twist.0), degrees(limits.twist.1)),
    }
}
