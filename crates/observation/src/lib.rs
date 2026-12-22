//! Evidence from the senses: what a sense reports to one observer (Decisions 0020-1,
//! 0021-1).
//!
//! The simulation produces observations and perception consumes them, with no dependency
//! between the two. An observation carries cues, never interpretations, and never a true
//! identity: its subject is a tracking handle that means something only to its observer.

mod feature;
mod observation;
mod observer_id;
mod perceived_position;
mod sense_kind;
mod subject;
mod tracking_handle;

pub use feature::Feature;
pub use observation::Observation;
pub use observer_id::ObserverId;
pub use perceived_position::PerceivedPosition;
pub use sense_kind::SenseKind;
pub use subject::Subject;
pub use tracking_handle::TrackingHandle;
