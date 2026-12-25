//! What the character's view holds, as plain data: beliefs and their ids (Decision
//! 0095-2).
//!
//! Perception produces it and the API's updates carry it. It depends only on `quantities`,
//! so the two sides share types without depending on each other.

mod belief;
mod belief_id;
mod belief_location;

pub use belief::Belief;
pub use belief_id::BeliefId;
pub use belief_location::BeliefLocation;
