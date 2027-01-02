//! The numbers a body is built and moves by (spec 0184, 4.2), in one place to find and change
//! in play. The strength and turning constants are set so the repository's character derives
//! 4.1's values (Decision 0184-13 point 3).

/// Gravity, in m/s²: what the legs' natural speeds and the lean answer to.
pub const GRAVITY: f64 = 9.81;
/// Walking's Froude number: a walk is √(share · g · L) for leg length L (Decision 0184-13).
pub const WALKING_FROUDE: f64 = 0.25;
/// Running's Froude number.
pub const RUNNING_FROUDE: f64 = 1.0;
/// Newtons of push per kilogram of the legs' muscle, at a muscle quality of 1.
pub const STRENGTH_PER_MUSCLE: f64 = 40.0;
/// Turns a second per newton of strength per kg·m² of resistance to turning about the
/// upright.
pub const TURN: f64 = 0.02;
/// How far the arms swing either way in a stride, in degrees: the capsule holds them.
pub const ARM_SWING: f64 = 30.0;
/// A cone's radius at its far end, as a share of its radius at its joint.
pub const TAPER: f64 = 0.8;
/// How round a box's edges are, as a share of its thinner half.
pub const ROUNDING: f64 = 0.3;
/// Where the eyes are up the head, as a share of its length from its joint.
pub const EYES_UP: f64 = 0.6;
/// How far forward of the head's axis the eyes are, as a share of its width.
pub const EYES_FORWARD: f64 = 0.8;
/// The step, in degrees, a flesh limit is first sought in; then it is narrowed to a
/// hundredth of a degree.
pub const FLESH_STEP: f64 = 1.0;
