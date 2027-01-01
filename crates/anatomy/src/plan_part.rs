//! A plan's parts and elements as plain data, what content fills (Decision 0184-10): shares of
//! the body's height and mass, from de Leva's table for the biped.

use crate::{ElementKind, Role, SliderUse};

/// A part's core: a cone with rounded ends, or a box with rounded edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CoreKind {
    /// A limb, the head.
    RoundCone,
    /// The trunk, a foot.
    RoundBox,
}

/// Whether a joint's range is narrowed by the flesh on either side of it, or is its own
/// limit's alone (Decision 0184-12 point 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Limited {
    /// It bends until its flesh meets, or its limit, whichever is first.
    Flesh,
    /// It bends to its limit.
    ItsOwn,
}

/// A joint's limits about its three axes, each a pair of degrees, least and most.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JointLimits {
    /// About its bending axis: bending forward, or back for a knee.
    pub flex: (f64, f64),
    /// Side to side.
    pub side: (f64, f64),
    /// Twisting about the way the part runs.
    pub twist: (f64, f64),
}

/// A part of a plan, as content gives it.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanPart {
    /// Its role.
    pub role: Role,
    /// The role of the part it hangs from; `None` for the root.
    pub parent: Option<Role>,
    /// Where its joint is from its parent's, as shares of the height.
    pub joint: [f64; 3],
    /// The way it runs from its joint at rest: one of the axes, either way.
    pub along: [f64; 3],
    /// The axis its joint bends about, positive for bending.
    pub bends_about: [f64; 3],
    /// Its core's kind.
    pub core: CoreKind,
    /// Its length, as a share of the height.
    pub length: f64,
    /// Its width: a cone's radius at the joint, a box's half width, as a share of the height.
    pub width: f64,
    /// Its depth, as a share of the height.
    pub depth: f64,
    /// Its mass, as a share of the body's.
    pub mass: f64,
    /// The share of its mass that is muscle.
    pub muscle: f64,
    /// The share of its mass that is fat.
    pub fat: f64,
    /// Its joint's limits.
    pub limits: JointLimits,
    /// Whether flesh narrows them.
    pub limited: Limited,
    /// The sliders that scale it.
    pub sliders: Vec<SliderUse>,
    /// Its surface elements.
    pub elements: Vec<PlanElement>,
}

/// A surface element of a plan, as content gives it.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanElement {
    /// Its kind.
    pub kind: ElementKind,
    /// Where it sits from its part's joint, as shares of the height.
    pub at: [f64; 3],
    /// Its radii, as shares of the height.
    pub radii: [f64; 3],
    /// Its mass, as a share of the body's.
    pub mass: f64,
    /// The share of its mass that is muscle.
    pub muscle: f64,
    /// The share of its mass that is fat.
    pub fat: f64,
    /// The sliders that scale it.
    pub sliders: Vec<SliderUse>,
}
