//! Showcase capture (spec 0005): `--still <frames>:<path>` saves a screenshot of the
//! window once that many frames have run; the spike quits once every still is saved.
//! Without `--still` the spike runs as before. CI runs it on a software renderer.
use std::path::PathBuf;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
};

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
    args: impl IntoIterator<Item = String>,
) -> Result<Vec<Still>, CaptureArgsError> {
    let mut args = args.into_iter();
    let mut stills = Vec::new();
    while let Some(flag) = args.next() {
        if flag != "--still" {
            return Err(CaptureArgsError(format!("unknown argument {flag}")));
        }
        let value = args
            .next()
            .ok_or_else(|| CaptureArgsError("--still needs <frames>:<path>".to_owned()))?;
        stills.push(still_from(&value)?);
    }
    Ok(stills)
}

fn still_from(value: &str) -> Result<Still, CaptureArgsError> {
    let malformed = || CaptureArgsError(format!("--still {value}: expected <frames>:<path>"));
    let (frames, path) = value.split_once(':').ok_or_else(malformed)?;
    let after_frames = frames.parse::<u32>().map_err(|_| malformed())?;
    if after_frames == 0 || path.is_empty() {
        return Err(malformed());
    }
    Ok(Still {
        after_frames,
        path: PathBuf::from(path),
    })
}

/// Which stills are due, and whether every one has been saved.
#[derive(Debug, Default, Resource)]
pub struct CapturePlan {
    pending: Vec<Still>,
    asked_for: usize,
    saved: usize,
    frames_run: u32,
}

impl CapturePlan {
    pub fn new(stills: Vec<Still>) -> Self {
        Self {
            asked_for: stills.len(),
            pending: stills,
            ..Self::default()
        }
    }

    /// Counts one more frame run, and returns the stills now due, in the order asked.
    pub fn next_frame(&mut self) -> Vec<Still> {
        self.frames_run = self.frames_run.saturating_add(1);
        let frames_run = self.frames_run;
        let (due, pending) = std::mem::take(&mut self.pending)
            .into_iter()
            .partition(|still| still.after_frames <= frames_run);
        self.pending = pending;
        due
    }

    /// Records that one due still has been saved.
    pub fn saved(&mut self) {
        self.saved = self.saved.saturating_add(1);
    }

    /// Whether the spike asked for stills and every one has been saved.
    pub fn is_done(&self) -> bool {
        self.asked_for > 0 && self.saved >= self.asked_for
    }
}

/// Takes the stills the command line asks for; does nothing without `--still`.
pub struct CapturePlugin;

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        match stills_from_args(std::env::args().skip(1)) {
            Ok(stills) if stills.is_empty() => {}
            Ok(stills) => {
                app.insert_resource(CapturePlan::new(stills))
                    .add_systems(Update, (take_due_stills, quit_when_saved));
            }
            Err(CaptureArgsError(reason)) => {
                error!("{reason}");
                app.add_systems(Startup, quit_with_error);
            }
        }
    }
}

fn take_due_stills(mut commands: Commands, mut plan: ResMut<CapturePlan>) {
    for still in plan.next_frame() {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(still.path))
            .observe(count_saved);
    }
}

fn count_saved(_captured: On<ScreenshotCaptured>, mut plan: ResMut<CapturePlan>) {
    plan.saved();
}

fn quit_when_saved(plan: Res<CapturePlan>, mut exit: MessageWriter<AppExit>) {
    if plan.is_done() {
        exit.write(AppExit::Success);
    }
}

fn quit_with_error(mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::error());
}

#[cfg(test)]
#[path = "capture.tests.rs"]
mod tests;
