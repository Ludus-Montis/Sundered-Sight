use std::num::NonZeroU16;

use form::{Bands, Feature};
use game_sim::{
    materials::{Feel, Fraction},
    world::Acuity,
};

/// How near an edge between two bands, as a share of a band, a value is felt as both
/// (Decision 0130-3).
const BLURRED: f64 = 0.25;

/// What a sense of `acuity` makes of `feel`: its hardness, roughness, coarseness and
/// slipperiness, each banded, in that order. The one place that lists the properties of a
/// feel a sense reports, for touch (a material's own) and sight (an appearance's apparent).
///
/// Cost: constant, four bandings; the caller collects them.
pub(crate) fn felt_as(feel: Feel, acuity: Acuity) -> impl Iterator<Item = Feature> {
    let banding =
        move |fraction, feature: fn(Bands) -> Feature| banded(fraction, acuity).map(feature);
    [
        banding(feel.hardness.fraction(), Feature::Hardness),
        banding(feel.roughness, Feature::Roughness),
        banding(feel.coarseness, Feature::Coarseness),
        banding(feel.slipperiness, Feature::Slipperiness),
    ]
    .into_iter()
    .flatten()
}

/// The bands a sense of `acuity` places `fraction` in, where a value lies along a property's
/// range: the band it falls in, or, within a quarter of a band of the edge with its
/// neighbour, both. `None` only if the bands can't be made, which a fraction never asks.
///
/// Cost: constant; no allocation.
fn banded(fraction: Fraction, acuity: Acuity) -> Option<Bands> {
    let count = acuity.bands();
    let along = fraction.value() * f64::from(count.get());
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
