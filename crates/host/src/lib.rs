//! Hosts one player's session (Decision 0095-4): steps the world on real time, runs the
//! character's senses, feeds its perception and tells the frontend what to draw (Decisions
//! 0020-1, 0020-2, 0095-3).

mod actor;
mod clock;
mod development;
mod development_line;
mod interpolator;
mod keyframe_pair;
mod keyframes;
mod match_by_id;
mod play_session;
mod posed;
mod shown;

use std::time::Duration;

pub use development::Development;
pub use play_session::PlaySession;

use actor::Actor;
use clock::Clock;
use interpolator::Interpolator;
use keyframe_pair::KeyframePair;
use keyframes::Keyframes;
use posed::Posed;
use shown::Shown;

/// The most real time one `advance` adds; the rest is dropped, so after a freeze the world
/// resumes rather than lurching forward (Decision 0095-3).
pub const MAX_ADVANCE: Duration = Duration::from_millis(250);
