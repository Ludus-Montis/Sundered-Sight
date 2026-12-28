use quantities::spatial::WorldDistance;

/// How many samples a region owns along each axis (Decision 0108-1).
pub const SAMPLES_PER_SIDE: usize = 16;
/// How many samples a region carries from each neighbour, on each side, so it can be drawn
/// alone: two, so the surface's normal can be found by central differences at the first
/// apron sample too (Decisions 0108-1, 0117-1).
pub const APRON: usize = 2;
pub(crate) const SIDE: usize = SAMPLES_PER_SIDE + 2 * APRON; // 20
pub(crate) const SPACING_METRES: f64 = 0.25;
#[expect(clippy::cast_precision_loss, reason = "16 converts to f64 exactly")]
pub(crate) const REGION_METRES: f64 = SAMPLES_PER_SIDE as f64 * SPACING_METRES; // 4 m
pub(crate) const ON_POINT: f64 = 1e-9; // how close to a sample point counts as on it
#[expect(clippy::cast_precision_loss, reason = "2 converts to f64 exactly")]
pub(crate) const APRON_METRES: f64 = APRON as f64 * SPACING_METRES; // 0.5 m

/// How far apart sight's samples are: 0.25 m, so a region is 4 m a side. A function, not a
/// constant, because a [`WorldDistance`] is made through a check.
///
/// # Panics
/// Never: 0.25 m is finite and not negative, so the check always passes.
#[expect(
    clippy::expect_used,
    reason = "0.25 m is finite and not negative, so it is always a distance"
)]
pub fn sample_spacing() -> WorldDistance {
    WorldDistance::from_metres(SPACING_METRES).expect("0.25 m is a distance")
}

/// `steps` samples along from `start` metres.
#[expect(
    clippy::cast_precision_loss,
    reason = "steps within a region (at most 20) convert to f64 exactly"
)]
pub(crate) fn along(start: f64, steps: usize) -> f64 {
    start + steps as f64 * SPACING_METRES
}
