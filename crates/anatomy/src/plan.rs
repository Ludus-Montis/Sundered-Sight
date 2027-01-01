use std::collections::BTreeMap;

use quantities::spatial::Direction;

use crate::{Limited, PlanError, PlanPart, Role, Slider, SliderRange};

/// How close to the whole body the mass shares must sum.
const WHOLE: f64 = 1e-6;

/// A body plan (Decision 0184-10): its parts in order, parents first, with their joints,
/// limits and shares, and its sliders' ranges. Checked once, built into bodies by
/// [`Plan::build`](crate::Plan::build).
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub(crate) parts: Vec<PlanPart>,
    pub(crate) ranges: BTreeMap<Slider, (f64, f64)>,
}

impl Plan {
    /// A plan of `parts`, in order, and `ranges`.
    ///
    /// # Errors
    /// - [`PlanError::Empty`], [`PlanError::RootNotFirst`], [`PlanError::RoleTwice`],
    ///   [`PlanError::UnknownParent`] or [`PlanError::ParentAfterChild`] if the parts aren't
    ///   one tree, root first, parents before children.
    /// - [`PlanError::MassDoesntAddUp`] if the shares don't weigh the whole body.
    /// - [`PlanError::NoFleshAt`] if a joint limited by flesh has none on one side.
    /// - [`PlanError::NotADirection`] if a part's axes aren't directions.
    pub fn new(parts: Vec<PlanPart>, ranges: Vec<SliderRange>) -> Result<Plan, PlanError> {
        check_tree(&parts)?;
        check_mass(&parts)?;
        check_flesh(&parts)?;
        check_axes(&parts)?;
        let ranges = ranges
            .into_iter()
            .map(|range| (range.slider, (range.low, range.high)))
            .collect();
        Ok(Plan { parts, ranges })
    }
}

/// One root, first; every role once; every parent before its child. Quadratic in the parts
/// (a plan is a few dozen, checked once).
fn check_tree(parts: &[PlanPart]) -> Result<(), PlanError> {
    let first = parts.first().ok_or(PlanError::Empty)?;
    if first.parent.is_some() {
        return Err(PlanError::RootNotFirst);
    }
    for (index, part) in parts.iter().enumerate() {
        let (before, after) = parts.split_at(index);
        if before.iter().any(|earlier| earlier.role == part.role) {
            return Err(PlanError::RoleTwice(part.role));
        }
        let Some(parent) = part.parent else { continue };
        if before.iter().any(|earlier| earlier.role == parent) {
            continue;
        }
        return Err(if after.iter().any(|later| later.role == parent) {
            PlanError::ParentAfterChild(part.role)
        } else {
            PlanError::UnknownParent(part.role)
        });
    }
    Ok(())
}

fn check_mass(parts: &[PlanPart]) -> Result<(), PlanError> {
    let total: f64 = parts
        .iter()
        .map(|part| part.mass + part.elements.iter().map(|e| e.mass).sum::<f64>())
        .sum();
    if (total - 1.0).abs() <= WHOLE {
        Ok(())
    } else {
        Err(PlanError::MassDoesntAddUp { total })
    }
}

fn check_flesh(parts: &[PlanPart]) -> Result<(), PlanError> {
    let has_flesh = |role: Option<Role>| {
        parts
            .iter()
            .any(|part| Some(part.role) == role && !part.elements.is_empty())
    };
    for part in parts.iter().filter(|part| part.limited == Limited::Flesh) {
        if part.elements.is_empty() || !has_flesh(part.parent) {
            return Err(PlanError::NoFleshAt(part.role));
        }
    }
    Ok(())
}

fn check_axes(parts: &[PlanPart]) -> Result<(), PlanError> {
    let direction = |[x, y, z]: [f64; 3]| Direction::from_components(x, y, z).is_ok();
    match parts
        .iter()
        .find(|part| !direction(part.along) || !direction(part.bends_about))
    {
        Some(part) => Err(PlanError::NotADirection(part.role)),
        None => Ok(()),
    }
}
