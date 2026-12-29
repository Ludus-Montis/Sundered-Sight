//! Evidence from the senses: what a sense reports to one observer (Decisions 0020-1,
//! 0021-1).
//!
//! The simulation produces observations and perception consumes them, with no dependency
//! between the two. An observation carries cues, never interpretations, and never a true
//! identity: its subject is a presence number that means something only to its observer.

mod contact_part;
mod noticed;
mod observation;
mod observer_id;
mod perceived_position;
mod presence_number;

pub use contact_part::ContactPart;
/// What a sense reports of its subject: defined in `form` beside the palette that lists
/// features (Decision 0110-1), re-exported so presences and places share one type.
pub use form::Feature;
/// Which sense reported something: in `form` too, so beliefs can say how a feature is known
/// (Decision 0130-3).
pub use form::SenseKind;
pub use noticed::Noticed;
pub use observation::Observation;
pub use observer_id::ObserverId;
pub use perceived_position::PerceivedPosition;
pub use presence_number::PresenceNumber;
