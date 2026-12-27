//! The shapes of things and what is seen of them (Decision 0108-3): terrain regions, the
//! sampled volume a region carries, and the tops found in it (Decision 0108-1).
//!
//! Shared data between the senses, perception and the client, so one volume passes from
//! evidence to belief to update without a copy. Only shapes and what is seen of them belong
//! here.
