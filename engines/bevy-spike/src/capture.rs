//! Showcase capture (spec 0005): `--still <frames>:<path>` saves a screenshot of the
//! window once that many frames have run; the spike quits once every still is saved.
//! Without `--still` the spike runs as before. CI runs it on a software renderer.
#![cfg_attr(not(test), allow(dead_code))] // Red phase: wired into the app when green.
use std::path::PathBuf;

/// One screenshot to save: after how many frames, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Still {
    pub after_frames: u32,
    pub path: PathBuf,
}

/// Arguments the spike can't read, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureArgsError(pub String);

/// The stills asked for by the command-line arguments (without the program name).
pub fn stills_from_args(
    _args: impl IntoIterator<Item = String>,
) -> Result<Vec<Still>, CaptureArgsError> {
    unimplemented!("red phase")
}

/// Which stills are due, and whether every one has been saved.
#[derive(Debug, Default)]
pub struct CapturePlan;

impl CapturePlan {
    pub fn new(_stills: Vec<Still>) -> Self {
        unimplemented!("red phase")
    }

    /// Counts one more frame run, and returns the stills now due.
    pub fn next_frame(&mut self) -> Vec<Still> {
        unimplemented!("red phase")
    }

    /// Records that one due still has been saved.
    pub fn saved(&mut self) {
        unimplemented!("red phase")
    }

    /// Whether the spike asked for stills and every one has been saved.
    pub fn is_done(&self) -> bool {
        unimplemented!("red phase")
    }
}

#[cfg(test)]
#[path = "capture.tests.rs"]
mod tests;
