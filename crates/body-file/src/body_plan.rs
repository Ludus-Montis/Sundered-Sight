//! A plan read from content, with its presets (spec 0184, 4.2; Decision 0184-10 point 4).

use std::collections::BTreeMap;

use anatomy::{Body, Build, Plan, Slider};
use quantities::{motion::Mass, spatial::WorldDistance};

use crate::BodyFileError;

/// The plan and its presets by name, each a set of slider values.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyPlan {
    pub(crate) plan: Plan,
    pub(crate) presets: BTreeMap<String, Vec<(Slider, f64)>>,
}

impl BodyPlan {
    /// The plan.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// Whether the plan has a preset named `name`.
    pub fn has_preset(&self, name: &str) -> bool {
        self.presets.contains_key(name)
    }

    /// A body of `preset`, `height` tall and `mass` heavy, `sliders` set over the preset's.
    ///
    /// # Errors
    /// - [`BodyFileError::UnknownPreset`] for a preset the plan hasn't.
    /// - [`BodyFileError::Build`] for a slider outside its range, or a body that won't stand.
    pub fn build(
        &self,
        preset: &str,
        height: WorldDistance,
        mass: Mass,
        sliders: &[(Slider, f64)],
    ) -> Result<Body, BodyFileError> {
        let preset = self
            .presets
            .get(preset)
            .ok_or_else(|| BodyFileError::UnknownPreset(preset.to_owned()))?;
        let build = preset
            .iter()
            .chain(sliders)
            .fold(Build::new(height, mass), |build, &(slider, value)| {
                build.with(slider, value)
            });
        self.plan.build(&build).map_err(BodyFileError::Build)
    }
}
