//! What the character's view holds, as plain data: beliefs, their ids and what each holds
//! (Decisions 0095-2, 0108-2), and the readings of what it takes things to be (Decision
//! 0130-5).
//!
//! Perception produces it and the API's updates carry it. It depends only on `quantities` and
//! `form`, so the two sides share types without depending on each other.

mod belief;
mod belief_content;
mod belief_id;
mod belief_location;
mod guess;
mod kind_id;
mod known_feature;
mod known_kind;
mod reading;

pub use belief::Belief;
pub use belief_content::BeliefContent;
pub use belief_id::BeliefId;
pub use belief_location::BeliefLocation;
pub use guess::Guess;
pub use kind_id::KindId;
pub use known_feature::KnownFeature;
pub use known_kind::KnownKind;
pub use reading::Reading;
