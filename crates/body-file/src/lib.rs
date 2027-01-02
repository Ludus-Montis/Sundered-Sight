//! The body plan's content format (spec 0184, 4.2): `content/base/body.json5`, read into
//! `anatomy`'s plan. `game` reads it at start (Decision 0109-1); the headless crates' tests read
//! the repository's own biped through it, so every test body is the real one from content.

mod body_file_error;
mod body_plan;
mod built;
mod format;
mod names;
mod reading;

use anatomy::{Body, Plan, Slider};
use quantities::{motion::Mass, spatial::WorldDistance};

pub use body_file_error::BodyFileError;
pub use body_plan::BodyPlan;
pub use names::slider_named;

use crate::format::PlanFile;

/// The repository's own plan, built into the crate for the headless crates' tests.
const REPOSITORY_PLAN: &str = include_str!("../../../content/base/body.json5");

/// The plan `text` gives, in JSON5, with its presets. Linear in its parts and presets.
///
/// # Errors
/// - [`BodyFileError::Format`] for text that isn't the plan's JSON5.
/// - A name no biped has, by what it names: [`BodyFileError::UnknownRole`] and so on.
/// - [`BodyFileError::Plan`] for parts that make no plan.
pub fn plan(text: &str) -> Result<BodyPlan, BodyFileError> {
    let file: PlanFile =
        json5::from_str(text).map_err(|error| BodyFileError::Format(error.to_string()))?;
    let plan =
        Plan::new(reading::parts(&file)?, reading::ranges(&file)?).map_err(BodyFileError::Plan)?;
    let presets = file
        .presets
        .iter()
        .map(|(name, sliders)| {
            let sliders = sliders
                .iter()
                .map(|(slider, &value)| {
                    slider_named(slider)
                        .map(|slider| (slider, value))
                        .ok_or_else(|| BodyFileError::UnknownSlider(slider.clone()))
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok((name.clone(), sliders))
        })
        .collect::<Result<_, BodyFileError>>()?;
    Ok(BodyPlan { plan, presets })
}

/// The repository's own biped, its male preset, `height` tall and `mass` heavy with `sliders`
/// set: every test body is the real one from content (spec 0184, 4.2). Each distinct biped is
/// built once a process and cloned after, so a test may ask for it as often as it likes.
///
/// # Errors
/// - Any of [`plan`]'s, were the repository's file wrong.
/// - [`BodyFileError::Build`] for a slider outside its range.
pub fn biped(
    height: WorldDistance,
    mass: Mass,
    sliders: &[(Slider, f64)],
) -> Result<Body, BodyFileError> {
    let key = built::key(height.metres(), mass.kilograms(), sliders);
    if let Some(body) = built::find(&key) {
        return Ok(body);
    }
    let body = plan(REPOSITORY_PLAN)?.build("male", height, mass, sliders)?;
    built::keep(key, &body);
    Ok(body)
}

/// The repository's own plan, for tests that want its parts.
///
/// # Errors
/// - Any of [`plan`]'s, were the repository's file wrong.
pub fn repository_plan() -> Result<BodyPlan, BodyFileError> {
    plan(REPOSITORY_PLAN)
}
