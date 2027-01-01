//! The numbers a body's movement is tuned by (spec 0184, 4.1 points 2, 8 and 10), in one place
//! to find and change in play. Strength, mass, walking speed and turn rate are the body's own,
//! from its body (spec 0184, 4.2); these are the rules that turn them into steps and jumps.

use crate::time::SimDuration;

/// How many times its step height the baseline character's full jump lifts its feet, as tested
/// on the repository's content (point 10): a target to feel right, not every body's floor.
pub const CLEARANCE_MARGIN: f64 = 1.25;

/// How long the legs' strength acts in a full push: half a second, 15 ticks. 500 N over it is
/// 250 N·s, 3.1 m/s for 80 kg, about half a metre high (point 2).
pub const PUSH_TIME: SimDuration = SimDuration::from_ticks(15);
/// Ticks of holding that reach the full push: a quarter of a second, rounded up.
pub const FULL_HOLD: u32 = 8;
/// The share of the full push a tap gives: a hop.
pub const HOP: f64 = 0.4;
/// Ticks after leaving the ground in which a jump still counts.
pub const GRACE: u32 = 2;
/// What a release keeps of a rise, in the style where it cuts it (THROWAWAY, point 3).
pub const CUT: f64 = 0.4;

// THROWAWAY until 4.4's grip (spec 0184, 4.1 point 11; #201): a real mantle's pace comes from
// the arms, strength and skill then; its reach is the body's now (4.2).
/// How long a mantle takes, from the catch to standing on the ledge: 0.8 s, 24 ticks.
pub const MANTLE_TIME: SimDuration = SimDuration::from_ticks(24);

/// A body told where to look walks sideways at this share of its walking speed (point 9).
pub const SIDEWAYS_SHARE: f64 = 0.7;
/// And backwards at this share; between, the share follows the angle from its facing.
pub const BACKWARD_SHARE: f64 = 0.5;
