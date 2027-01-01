//! What is wrong with a body plan's file, or with a body asked of it.

use std::{error::Error, fmt};

use anatomy::{BuildError, PlanError};

/// Why a plan couldn't be read, or a body built from it.
#[derive(Debug, Clone, PartialEq)]
pub enum BodyFileError {
    /// The text isn't JSON5 of the plan's shape: what the parser said.
    Format(String),
    /// A part's role no biped has, or a sided role not mirrored.
    UnknownRole(String),
    /// An element's kind no biped has.
    UnknownKind(String),
    /// A core that is neither `cone` nor `box`.
    UnknownCore(String),
    /// A slider no body has.
    UnknownSlider(String),
    /// A dimension a slider can't scale.
    UnknownDimension(String),
    /// A preset the plan hasn't.
    UnknownPreset(String),
    /// The parts make no plan.
    Plan(PlanError),
    /// The plan builds no such body.
    Build(BuildError),
}

impl fmt::Display for BodyFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(message) => write!(f, "{message}"),
            Self::UnknownRole(name) => write!(f, "{name} isn't a part of a biped"),
            Self::UnknownKind(name) => write!(f, "{name} isn't an element of a biped"),
            Self::UnknownCore(name) => write!(f, "{name} isn't a core: cone or box"),
            Self::UnknownSlider(name) => write!(f, "{name} isn't a slider"),
            Self::UnknownDimension(name) => write!(f, "{name} isn't a dimension a slider scales"),
            Self::UnknownPreset(name) => write!(f, "{name} isn't a preset of the plan"),
            Self::Plan(error) => write!(f, "the parts make no plan: {error:?}"),
            Self::Build(BuildError::OutOfRange {
                slider,
                value,
                low,
                high,
            }) => write!(
                f,
                "{}: {value} is outside its range, {low} to {high}",
                crate::names::name_of(*slider)
            ),
            Self::Build(error) => write!(f, "no body builds: {error:?}"),
        }
    }
}

impl Error for BodyFileError {}
