//! Showcase capture (specs 0005 and 0007). `--still <frames>:<path>` saves a screenshot of
//! the window once that many frames have run; `--hold <first>:<last>:<keys>` holds keys
//! over those frames; `--clip <first>:<last>:<dir>` saves every frame in that range as
//! `<dir>/frame000000.png`, `frame000001.png`, …. The client quits once every screenshot is
//! saved. With any of them, each frame after the first runs exactly one tick (Decision
//! 0079-1), so a capture is the same however slowly it renders. Without them the client runs
//! as before. CI runs it on a software renderer.
use std::path::PathBuf;

use bevy::{
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    time::TimeUpdateStrategy,
};

/// One screenshot to save: after how many frames, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Still {
    pub after_frames: u32,
    pub path: PathBuf,
}

/// Keys to hold from frame `first` to frame `last`, both included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hold {
    pub first: u32,
    pub last: u32,
    pub keys: Vec<KeyCode>,
}

/// Frames `first` to `last`, both included, to save into `dir`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clip {
    pub first: u32,
    pub last: u32,
    pub dir: PathBuf,
}

impl Clip {
    fn frames(&self) -> usize {
        let frames = self.last.saturating_sub(self.first).saturating_add(1);
        usize::try_from(frames).unwrap_or(usize::MAX)
    }

    /// Where frame `frame` of the run is saved, if the clip covers it.
    fn path_on(&self, frame: u32) -> Option<PathBuf> {
        (self.first..=self.last)
            .contains(&frame)
            .then(|| self.dir.join(format!("frame{:06}.png", frame - self.first)))
    }
}

/// What the command line asks the client to capture and hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CaptureArgs {
    pub stills: Vec<Still>,
    pub holds: Vec<Hold>,
    pub clip: Option<Clip>,
}

/// Arguments the client can't read, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureArgsError(pub String);

/// What the command-line arguments (without the program name) ask for.
pub fn capture_args(
    args: impl IntoIterator<Item = String>,
) -> Result<CaptureArgs, CaptureArgsError> {
    let mut args = args.into_iter();
    let mut read = CaptureArgs::default();
    while let Some(flag) = args.next() {
        let mut value = |shape: &str| {
            args.next()
                .ok_or_else(|| CaptureArgsError(format!("{flag} needs {shape}")))
        };
        match flag.as_str() {
            "--still" => read.stills.push(still_from(&value("<frames>:<path>")?)?),
            "--hold" => read
                .holds
                .push(hold_from(&value("<first>:<last>:<keys>")?)?),
            "--clip" => {
                let clip = clip_from(&value("<first>:<last>:<dir>")?)?;
                if read.clip.replace(clip).is_some() {
                    return Err(CaptureArgsError("--clip given twice".to_owned()));
                }
            }
            _ => return Err(CaptureArgsError(format!("unknown argument {flag}"))),
        }
    }
    Ok(read)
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

/// `<first>:<last>:<rest>`, with 1 ≤ first ≤ last and `rest` not empty, or `None`.
fn range_and_rest(value: &str) -> Option<(u32, u32, &str)> {
    let mut parts = value.splitn(3, ':');
    let first = parts.next()?.parse::<u32>().ok()?;
    let last = parts.next()?.parse::<u32>().ok()?;
    let rest = parts.next()?;
    ((1..=last).contains(&first) && !rest.is_empty()).then_some((first, last, rest))
}

fn hold_from(value: &str) -> Result<Hold, CaptureArgsError> {
    let (first, last, names) = range_and_rest(value).ok_or_else(|| {
        CaptureArgsError(format!("--hold {value}: expected <first>:<last>:<keys>"))
    })?;
    let keys = names
        .split(',')
        .map(|name| {
            key_named(name)
                .ok_or_else(|| CaptureArgsError(format!("--hold {value}: unknown key {name}")))
        })
        .collect::<Result<_, _>>()?;
    Ok(Hold { first, last, keys })
}

fn clip_from(value: &str) -> Result<Clip, CaptureArgsError> {
    let (first, last, dir) = range_and_rest(value).ok_or_else(|| {
        CaptureArgsError(format!("--clip {value}: expected <first>:<last>:<dir>"))
    })?;
    Ok(Clip {
        first,
        last,
        dir: PathBuf::from(dir),
    })
}

/// The key a scenario names: those the player's keys map to a command (`keys.rs`), Shift to
/// run and Space to jump among them.
pub fn key_named(name: &str) -> Option<KeyCode> {
    Some(match name {
        "w" => KeyCode::KeyW,
        "a" => KeyCode::KeyA,
        "s" => KeyCode::KeyS,
        "d" => KeyCode::KeyD,
        "up" => KeyCode::ArrowUp,
        "down" => KeyCode::ArrowDown,
        "left" => KeyCode::ArrowLeft,
        "right" => KeyCode::ArrowRight,
        "shift" => KeyCode::ShiftLeft,
        "space" => KeyCode::Space,
        _ => return None,
    })
}

/// Which screenshots are due, which keys are held, and whether every screenshot is saved.
#[derive(Debug, Default, Resource)]
pub struct CapturePlan {
    pending: Vec<Still>,
    holds: Vec<Hold>,
    clip: Option<Clip>,
    asked_for: usize,
    saved: usize,
    frames_run: u32,
}

impl CapturePlan {
    pub fn new(args: CaptureArgs) -> Self {
        let clip_frames = args.clip.as_ref().map_or(0, Clip::frames);
        Self {
            asked_for: args.stills.len().saturating_add(clip_frames),
            pending: args.stills,
            holds: args.holds,
            clip: args.clip,
            ..Self::default()
        }
    }

    /// Counts one more frame run, and returns the screenshots now due: the stills in the
    /// order asked, then the clip's frame.
    pub fn next_frame(&mut self) -> Vec<PathBuf> {
        self.frames_run = self.frames_run.saturating_add(1);
        let frames_run = self.frames_run;
        let (due, pending): (Vec<Still>, _) = std::mem::take(&mut self.pending)
            .into_iter()
            .partition(|still| still.after_frames <= frames_run);
        self.pending = pending;
        let clip_frame = self.clip.as_ref().and_then(|clip| clip.path_on(frames_run));
        due.into_iter()
            .map(|still| still.path)
            .chain(clip_frame)
            .collect()
    }

    /// Presses the keys held on the current frame, and releases every other scripted key.
    pub fn hold_keys(&self, input: &mut ButtonInput<KeyCode>) {
        let frame = self.frames_run;
        let held_now = |key: KeyCode| {
            self.holds
                .iter()
                .any(|hold| (hold.first..=hold.last).contains(&frame) && hold.keys.contains(&key))
        };
        for &key in self.holds.iter().flat_map(|hold| &hold.keys) {
            if held_now(key) {
                input.press(key);
            } else {
                input.release(key);
            }
        }
    }

    /// Records that one due screenshot has been saved.
    pub fn saved(&mut self) {
        self.saved = self.saved.saturating_add(1);
    }

    /// Whether the client was asked for screenshots and every one has been saved.
    pub fn is_done(&self) -> bool {
        self.asked_for > 0 && self.saved >= self.asked_for
    }
}

/// Takes the screenshots and holds the keys the arguments ask for; does nothing without
/// them.
pub struct CapturePlugin {
    args: Result<CaptureArgs, CaptureArgsError>,
}

impl CapturePlugin {
    /// The plugin for these command-line arguments (without the program name).
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Self {
        Self {
            args: capture_args(args),
        }
    }
}

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        match &self.args {
            Ok(args) if *args == CaptureArgs::default() => {}
            Ok(args) => {
                // One tick a frame, so a capture doesn't depend on how fast frames render.
                app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1))
                    .insert_resource(CapturePlan::new(args.clone()))
                    .add_systems(Startup, make_clip_dir)
                    .add_systems(PreUpdate, play_frame.after(InputSystems))
                    .add_systems(Update, quit_when_saved);
            }
            Err(CaptureArgsError(reason)) => {
                error!("{reason}");
                app.add_systems(Startup, quit_with_error);
            }
        }
    }
}

fn make_clip_dir(plan: Res<CapturePlan>, mut exit: MessageWriter<AppExit>) {
    let Some(clip) = &plan.clip else {
        return;
    };
    if let Err(error) = std::fs::create_dir_all(&clip.dir) {
        error!("--clip: can't make {}: {error}", clip.dir.display());
        exit.write(AppExit::error());
    }
}

// After the input system and before the fixed step, so the tick this frame runs sees the
// keys held on it. Bevy takes one screenshot of a window a frame and skips any other, so a
// frame with several paths due (a still on a clip frame) takes one, saved to each path.
fn play_frame(
    mut commands: Commands,
    mut plan: ResMut<CapturePlan>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
) {
    let due = plan.next_frame();
    if !due.is_empty() {
        let mut screenshot = commands.spawn(Screenshot::primary_window());
        for path in due {
            screenshot.observe(save_to_disk(path)).observe(count_saved);
        }
    }
    plan.hold_keys(&mut keys);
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
