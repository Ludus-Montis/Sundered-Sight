use std::num::NonZeroU16;

use form::Bands;
use game_sim::world::Acuity;

/// How near an edge between two bands, as a share of a band, a value is felt as both
/// (Decision 0130-3).
const BLURRED: f64 = 0.25;

/// The bands a sense of `acuity` places `fraction` in, a value from 0 to 1 along a property's
/// range: the band it falls in, or, within a quarter of a band of the edge with its
/// neighbour, both. `None` only if `fraction` is off the range.
///
/// Cost: constant; no allocation.
pub(crate) fn banded(fraction: f64, acuity: Acuity) -> Option<Bands> {
    if !(0.0..=1.0).contains(&fraction) {
        return None;
    }
    let count = acuity.bands();
    let along = fraction * f64::from(count.get());
    let band = band_holding(along, count);
    let from = if along - f64::from(band) < BLURRED {
        band.saturating_sub(1)
    } else {
        band
    };
    let next = band.saturating_add(1);
    let to = if f64::from(next) - along < BLURRED {
        next.saturating_add(1).min(count.get())
    } else {
        next
    };
    Bands::new(from, to, count)
}

/// The band `along` falls in, counting `along` in bands from 0: its whole part, and the top
/// band for the top of the range.
fn band_holding(along: f64, count: NonZeroU16) -> u16 {
    let top = count.get().saturating_sub(1);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "along is from 0 to the count, which fits u16"
    )]
    let whole = along.floor() as u16;
    whole.min(top)
}
