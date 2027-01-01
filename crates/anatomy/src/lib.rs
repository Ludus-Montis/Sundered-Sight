//! A body (Decision 0184-15): its plan (Decision 0184-10), a body built from its height, mass
//! and sliders, with its parts, surface elements, masses and flesh limits (Decisions 0184-9,
//! 0184-12), the values it gives movement (Decision 0184-13), and its intended pose (Decision
//! 0184-11).
//!
//! Depends on `quantities` and `form` alone, never `game-sim`: the simulation fills the
//! solver's plain input and reads what a body gives.
