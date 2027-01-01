//! A body (Decision 0184-15): its plan (Decision 0184-10), a body built from its height, mass
//! and sliders, with its parts, surface elements, masses and flesh limits (Decisions 0184-9,
//! 0184-12), the values it gives movement (Decision 0184-13), and its intended pose (Decision
//! 0184-11).
//!
//! Depends on `quantities` and `form` alone, never `game-sim`: the simulation fills the
//! solver's plain input and reads what a body gives.

mod assemble;
mod balance;
mod balls;
mod body;
mod build;
mod building;
mod flesh;
mod gait;
mod joints;
mod legs;
mod moving;
mod pieces;
mod plan;
mod plan_error;
mod plan_part;
mod poser;
mod posing;
mod refine;
mod rig;
mod roles;
mod sizing;
mod sliders;
mod stance;
mod stepping;
mod trunk;
pub mod tuning;
mod turns;
mod values;
mod vector;

pub use body::{Body, JointRange};
pub use build::{Build, BuildError};
pub use moving::{Ground, Moving};
pub use pieces::{Extent, Piece};
pub use plan::Plan;
pub use plan_error::PlanError;
pub use plan_part::{CoreKind, JointLimits, Limited, PlanElement, PlanPart};
pub use poser::Poser;
pub use roles::{ElementKind, Role, Side};
pub use sliders::{Dimension, Slider, SliderRange, SliderUse};
