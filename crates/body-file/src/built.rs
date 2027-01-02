//! The test bodies built so far: building one searches every joint's flesh limit, seconds in a
//! test build, so each distinct biped is built once a process and cloned after.

use std::sync::Mutex;

use anatomy::{Body, Slider};

/// What a biped is built from: its height and mass in metres and kilograms, and its sliders,
/// each as the bits of its value, so a key compares exactly.
type Key = (u64, u64, Vec<(Slider, u64)>);

/// The bodies built so far, by what they were built from: a handful a test process.
static BUILT: Mutex<Vec<(Key, Body)>> = Mutex::new(Vec::new());

/// The most bodies kept: past it a biped is built afresh each time, so a caller asking for many
/// different ones, as no test does, keeps no more than this.
const MOST_KEPT: usize = 32;

pub(crate) fn key(height: f64, mass: f64, sliders: &[(Slider, f64)]) -> Key {
    (
        height.to_bits(),
        mass.to_bits(),
        sliders
            .iter()
            .map(|&(slider, value)| (slider, value.to_bits()))
            .collect(),
    )
}

/// The body built from `key` before, if any. Linear in the bodies built so far.
pub(crate) fn find(key: &Key) -> Option<Body> {
    let built = BUILT.lock().ok()?;
    built
        .iter()
        .find(|(built, _)| built == key)
        .map(|(_, body)| body.clone())
}

/// Keeps `body`, built from `key`, for the next test that asks for it, unless `MOST_KEPT` are
/// kept already.
pub(crate) fn keep(key: Key, body: &Body) {
    if let Ok(mut built) = BUILT.lock()
        && built.len() < MOST_KEPT
    {
        built.push((key, body.clone()));
    }
}

#[cfg(test)]
#[path = "built.tests.rs"]
mod tests;
