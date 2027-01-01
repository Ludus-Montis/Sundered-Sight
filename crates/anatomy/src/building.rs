//! Building a body from its plan (Decisions 0184-9 to 0184-13): the sized parts scaled to
//! stand at the build's height, their shape, the joints' ranges where flesh meets, the masses
//! and the values the body gives.

use std::sync::Arc;

use form::{BodyShape, PartId, Pose};
use quantities::motion::Mass;

use crate::{
    Body, Build, BuildError, ElementKind, JointRange, Plan,
    assemble::{rest, scaled, shape},
    balance::points,
    body::Moves,
    flesh::range,
    joints::Axes,
    pieces::{extent, placed},
    sizing::{SizedPart, check_sliders, sized},
    values::Valued,
};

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
            axes: parts
                .iter()
                .map(|part| Axes::of(part.along, part.bends_about))
                .collect(),
            points: points(&parts),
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
