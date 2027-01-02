//! The numbers a body is built and moves by (spec 0184, 4.2), in one place to find and change
//! in play. The strength and turning constants are set so the repository's character derives
//! 4.1's values (Decision 0184-13 point 3).

use std::num::NonZeroU32;

use quantities::motion::TurnRate;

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
pub const TURN: f64 = 0.00285;
/// The most the arms swing either way in a stride, in degrees.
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

/// How fast the head turns to the look: quicker than the body, so it never snaps (point 8).
pub const HEAD_TURN_RATE: TurnRate =
    TurnRate::from_degrees_per_second(match NonZeroU32::new(360) {
        Some(degrees) => degrees,
        None => NonZeroU32::MIN,
    });
/// The share of the look's turn past the neck that the spine takes, of its twist (point 8).
pub const LOOK_SPINE_SHARE: f64 = 0.5;
/// The share of the angle balance asks for the legs' acceleration that the body leans
/// (point 10): about 10° at the character's strongest start.
pub const LEAN_SHARE: f64 = 0.3;
/// How long the lean takes to settle, in seconds: most of the way in a few ticks.
pub const LEAN_TIME: f64 = 0.1;
/// The most the body leans, in degrees: the capsule holds it leaning so far each way
/// (spec 0184, 4.2 point 5, owner's choice).
pub const LEAN_MOST: f64 = 10.0;
/// How far a running body leans forward at a steady speed, in degrees.
pub const RUNNING_LEAN: f64 = 5.0;
/// How far the trunk leans forward in the deepest crouch, in degrees (point 11).
pub const CROUCH_LEAN: f64 = 12.0;
/// The share of the lean the pelvis takes; the spine takes the rest.
pub const PELVIS_LEAN: f64 = 0.5;
/// The most the hips turn towards a diagonal move, in degrees, within the spine's twist
/// (point 9).
pub const HIP_TURN: f64 = 20.0;
/// How far the arms swing against the legs, as a share of a leg's swing.
pub const ARM_GAIT: f64 = 0.6;
/// A step's natural time, in units of √(leg / g), standing; quicker as it speeds up.
pub const CADENCE: f64 = 1.6;
/// A backwards step's time, as a share of a forward one's.
pub const BACK_STEP: f64 = 0.7;
/// The furthest a foot steps out sideways in one step, as a share of the leg.
pub const SIDE_STEP: f64 = 0.2;
/// The furthest a foot lands ahead of or behind its hip, as a share of the leg.
pub const STRIDE: f64 = 0.3;
/// The quickest step, in seconds.
pub const SHORTEST_STEP: f64 = 0.1;
/// How high a swinging foot lifts, as a share of the leg.
pub const STEP_LIFT: f64 = 0.05;
/// The most of its length a leg reaches while stepping, so a straight knee never snaps.
pub const MOST_REACH: f64 = 0.98;
/// Below this speed, in m/s, a body stands rather than walks.
pub const MOVING: f64 = 0.05;
/// How far from where it should stand, in metres, a foot of a standing body is stepped in.
pub const SETTLED: f64 = 0.02;
/// How fast the pelvis rises back to its height, in m/s; it lowers at once.
pub const PELVIS_RISE: f64 = 0.5;
/// How long the pelvis takes to rise back by most of the way to its height, in seconds: it
/// closes the gap at its share a second, never slower than `PELVIS_RISE`, so it follows a step
/// up rather than sinking into it.
pub const PELVIS_CATCH_UP: f64 = 0.1;
/// How many rounds the whole-body refinement runs towards balance each tick (Decision
/// 0184-11 point 5).
pub const REFINING_ROUNDS: usize = 4;
/// How far each round leans the body per metre of imbalance, in radians: half the way a
/// trunk's lean moves its balance, so it stays near the start.
pub const BALANCE_GAIN: f64 = 2.0;
/// How far, in metres, the balance point may stray before the refinement answers it: the
/// legs' own swing moves the centre of mass about this much.
pub const BALANCE_SLACK: f64 = 0.03;
/// How near balance, in metres, the refinement stops early: an imbalance this small leaves
/// nothing to lean for.
pub const BALANCED: f64 = 1e-9;
