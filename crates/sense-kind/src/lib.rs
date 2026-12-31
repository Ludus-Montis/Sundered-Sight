//! Which sense (Decision 0169-6): the one list of senses, below the simulation, so that
//! `game-sim` can keep a creature's abilities by sense and the senses, perception and the
//! client can name the sense an observation came from, with one type between them. `form`
//! re-exports it.
//!
//! Senses as content, with ids in place of this enum, are #179.

mod sense_kind;

pub use sense_kind::SenseKind;
