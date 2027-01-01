use std::collections::BTreeMap;

use quantities::{motion::Mass, spatial::WorldDistance};

use crate::Slider;

/// How a body is built from its plan (Decision 0184-10): its height, its mass and its sliders,
/// every slider not named at 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Build {
    /// Its standing height, soles to the top of its head.
    pub height: WorldDistance,
    /// Its whole mass.
    pub mass: Mass,
    /// Its sliders, by name.
    pub sliders: BTreeMap<Slider, f64>,
}

impl Build {
    /// A build of `height` and `mass`, every slider at 1.
    pub fn new(height: WorldDistance, mass: Mass) -> Build {
        Build {
            height,
            mass,
            sliders: BTreeMap::new(),
        }
    }

    /// This build with `slider` at `value`.
    #[must_use]
    pub fn with(mut self, slider: Slider, value: f64) -> Build {
        self.sliders.insert(slider, value);
        self
    }

    /// `slider`'s value: 1 unless named.
    pub(crate) fn value(&self, slider: Slider) -> f64 {
        self.sliders.get(&slider).copied().unwrap_or(1.0)
    }
}

/// Why a plan can't be built as asked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BuildError {
    /// `slider` at `value` is outside the plan's range for it, `low` to `high`; a slider the
    /// plan gives no range is held at 1.
    OutOfRange {
        /// Which slider.
        slider: Slider,
        /// What it was set to.
        value: f64,
        /// Its least value.
        low: f64,
        /// Its greatest value.
        high: f64,
    },
    /// The sized parts make no body that stands and moves: a height, strength, speed or turn
    /// rate that isn't one.
    Unworkable,
}
