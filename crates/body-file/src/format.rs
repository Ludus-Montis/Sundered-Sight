//! The plan's JSON5 shape as content writes it: parts in order, parents first, a part given once
//! for both sides when it is `mirrored`, its right side written and its left made by reflection.

use std::collections::BTreeMap;

use serde::Deserialize;

/// The whole file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlanFile {
    pub(crate) parts: Vec<PartFile>,
    /// Each slider's range, `[low, high]`, by its snake-case name.
    pub(crate) sliders: BTreeMap<String, [f64; 2]>,
    /// Each preset's sliders by name.
    pub(crate) presets: BTreeMap<String, BTreeMap<String, f64>>,
}

/// A part, or a pair of them when `mirrored`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PartFile {
    pub(crate) role: String,
    #[serde(default)]
    pub(crate) parent: Option<String>,
    #[serde(default)]
    pub(crate) mirrored: bool,
    pub(crate) core: String,
    pub(crate) joint: [f64; 3],
    pub(crate) along: [f64; 3],
    pub(crate) bends_about: [f64; 3],
    pub(crate) length: f64,
    pub(crate) width: f64,
    pub(crate) depth: f64,
    pub(crate) mass: f64,
    pub(crate) muscle: f64,
    pub(crate) fat: f64,
    pub(crate) limits: LimitsFile,
    #[serde(default)]
    pub(crate) limited_by_flesh: bool,
    #[serde(default)]
    pub(crate) sliders: BTreeMap<String, UseFile>,
    #[serde(default)]
    pub(crate) elements: Vec<ElementFile>,
}

/// A joint's limits in degrees, each `[least, most]`.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LimitsFile {
    pub(crate) flex: [f64; 2],
    pub(crate) side: [f64; 2],
    pub(crate) twist: [f64; 2],
}

/// A surface element, or a pair of them on a part's two sides when `mirrored`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ElementFile {
    pub(crate) kind: String,
    #[serde(default)]
    pub(crate) mirrored: bool,
    pub(crate) at: [f64; 3],
    pub(crate) radii: [f64; 3],
    pub(crate) mass: f64,
    pub(crate) muscle: f64,
    pub(crate) fat: f64,
    #[serde(default)]
    pub(crate) sliders: BTreeMap<String, UseFile>,
}

/// What a slider scales: a dimension at a weight of 1, or `[dimension, weight]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub(crate) enum UseFile {
    Dimension(String),
    Weighted(String, f64),
}
