//! One character's knowledge and beliefs, updated from observations (Decisions 0020-1,
//! 0021-1).
//!
//! Perception never sees the truth: it depends on neither `game-sim` nor `senses`, so it can
//! only believe what the senses report. Its outward view is `view::Belief`.

mod belief_record;
mod evidence;
mod felt_patches;
mod perception;
mod sensed_presence;

use belief_record::BeliefRecord;
use evidence::Evidence;
use felt_patches::FeltPatches;
pub use perception::Perception;
use sensed_presence::SensedPresence;
