//! The file's parts as `anatomy`'s plan: each mirrored part or element made for both sides, the
//! left by reflecting the right across the body's middle.

use anatomy::{
    CoreKind, JointLimits, Limited, PlanElement, PlanPart, Role, Side, SliderRange, SliderUse,
};

use crate::{
    BodyFileError,
    format::{ElementFile, LimitsFile, PartFile, PlanFile, UseFile},
    names::{dimension_named, kind_named, role_named, slider_named},
};

/// The sides a part or element given once stands for: both if mirrored, else none.
fn sides(mirrored: bool) -> &'static [Option<Side>] {
    if mirrored {
        &[Some(Side::Left), Some(Side::Right)]
    } else {
        &[None]
    }
}

/// A place written for the right side, on `side`: the left reflected across the middle.
fn placed([x, y, z]: [f64; 3], side: Option<Side>) -> [f64; 3] {
    if side == Some(Side::Left) {
        [-x, y, z]
    } else {
        [x, y, z]
    }
}

/// An axis written for the right side, on `side`: an axis reflects as a turn does.
fn axis([x, y, z]: [f64; 3], side: Option<Side>) -> [f64; 3] {
    if side == Some(Side::Left) {
        [x, -y, -z]
    } else {
        [x, y, z]
    }
}

/// Limits written for the right side, on `side`: reflected, side and twist run the other way.
fn limits(file: LimitsFile, side: Option<Side>) -> JointLimits {
    let pair = |[low, high]: [f64; 2]| (low, high);
    let flipped = |[low, high]: [f64; 2]| {
        if side == Some(Side::Left) {
            (-high, -low)
        } else {
            (low, high)
        }
    };
    JointLimits {
        flex: pair(file.flex),
        side: flipped(file.side),
        twist: flipped(file.twist),
    }
}

/// The slider uses `file` names.
fn uses(
    file: &std::collections::BTreeMap<String, UseFile>,
) -> Result<Vec<SliderUse>, BodyFileError> {
    file.iter()
        .map(|(name, used)| {
            let slider =
                slider_named(name).ok_or_else(|| BodyFileError::UnknownSlider(name.clone()))?;
            let (dimension, weight) = match used {
                UseFile::Dimension(dimension) => (dimension, 1.0),
                UseFile::Weighted(dimension, weight) => (dimension, *weight),
            };
            let dimension = dimension_named(dimension)
                .ok_or_else(|| BodyFileError::UnknownDimension(dimension.clone()))?;
            Ok(SliderUse {
                slider,
                dimension,
                weight,
            })
        })
        .collect()
}

fn elements(
    files: &[ElementFile],
    part_side: Option<Side>,
) -> Result<Vec<PlanElement>, BodyFileError> {
    let mut elements = Vec::new();
    for file in files {
        // An element of a mirrored part is made once, on the part's own side, as the part is
        // made once a side; only an element of an unmirrored part is mirrored by itself.
        let own: &[Option<Side>] = if part_side.is_some() {
            &[None]
        } else {
            sides(file.mirrored)
        };
        for &side in own {
            let side = part_side.or(side);
            let kind = kind_named(&file.kind, side)
                .ok_or_else(|| BodyFileError::UnknownKind(file.kind.clone()))?;
            elements.push(PlanElement {
                kind,
                at: placed(file.at, side),
                radii: file.radii,
                mass: file.mass,
                muscle: file.muscle,
                fat: file.fat,
                sliders: uses(&file.sliders)?,
            });
        }
    }
    Ok(elements)
}

fn role(name: &str, side: Option<Side>) -> Result<Role, BodyFileError> {
    role_named(name, side)
        .or_else(|| role_named(name, None))
        .ok_or_else(|| BodyFileError::UnknownRole(name.to_owned()))
}

fn part(file: &PartFile, side: Option<Side>) -> Result<PlanPart, BodyFileError> {
    Ok(PlanPart {
        role: role(&file.role, side)?,
        parent: file
            .parent
            .as_deref()
            .map(|parent| role(parent, side))
            .transpose()?,
        joint: placed(file.joint, side),
        along: placed(file.along, side),
        bends_about: axis(file.bends_about, side),
        core: match file.core.as_str() {
            "cone" => CoreKind::RoundCone,
            "box" => CoreKind::RoundBox,
            other => return Err(BodyFileError::UnknownCore(other.to_owned())),
        },
        length: file.length,
        width: file.width,
        depth: file.depth,
        mass: file.mass,
        muscle: file.muscle,
        fat: file.fat,
        limits: limits(file.limits, side),
        limited: if file.limited_by_flesh {
            Limited::Flesh
        } else {
            Limited::ItsOwn
        },
        sliders: uses(&file.sliders)?,
        elements: elements(&file.elements, side)?,
    })
}

/// Every part the file gives, in order, both sides of each mirrored one.
pub(crate) fn parts(file: &PlanFile) -> Result<Vec<PlanPart>, BodyFileError> {
    file.parts
        .iter()
        .flat_map(|given| {
            sides(given.mirrored)
                .iter()
                .map(move |&side| part(given, side))
        })
        .collect()
}

/// Each slider's range the file gives.
pub(crate) fn ranges(file: &PlanFile) -> Result<Vec<SliderRange>, BodyFileError> {
    file.sliders
        .iter()
        .map(|(name, &[low, high])| {
            let slider =
                slider_named(name).ok_or_else(|| BodyFileError::UnknownSlider(name.clone()))?;
            Ok(SliderRange { slider, low, high })
        })
        .collect()
}

#[cfg(test)]
#[path = "reading.tests.rs"]
mod tests;
