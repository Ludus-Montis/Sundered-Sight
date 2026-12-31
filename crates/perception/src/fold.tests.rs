//! Spec 0130, 3b.3b settled point 6: senses that agree share one feature, which keeps the
//! narrower bands; the first sense's on a tie.
use std::num::NonZeroU16;

use form::{Bands, Feature, PerceivedColour, Property, SenseKind};
use view::KnownFeature;

use super::fold;
use crate::made_out::MadeOut;

/// `seen` by sight, then `felt` by touch, folded.
fn folded(seen: &[Feature], felt: &[Feature]) -> Vec<KnownFeature> {
    fold(&[
        MadeOut {
            by: SenseKind::Sight,
            features: seen,
        },
        MadeOut {
            by: SenseKind::Touch,
            features: felt,
        },
    ])
}

fn hardness(from: u16, to: u16, of: u16) -> Feature {
    let of = NonZeroU16::new(of).expect("not zero");
    Feature::Banded(
        Property::Hardness,
        Bands::new(from, to, of).expect("within the count"),
    )
}

fn by(feature: Feature, senses: &[SenseKind]) -> KnownFeature {
    KnownFeature {
        feature,
        by: senses.to_vec(),
    }
}

#[test]
fn the_narrower_bands_are_kept_by_their_width() {
    // 0.5 to 0.9 and 0.3 to 0.6 agree; the second is narrower (0.3 to 0.4), though its end
    // is the larger multiple of its start.
    let (seen, felt) = (hardness(5, 9, 10), hardness(3, 6, 10));

    assert_eq!(
        folded(&[seen], &[felt]),
        [by(felt, &[SenseKind::Sight, SenseKind::Touch])]
    );
}

#[test]
fn on_a_tie_the_first_senses_bands_are_kept() {
    // Both a quarter wide, and overlapping.
    let (seen, felt) = (hardness(2, 3, 4), hardness(5, 7, 8));

    assert_eq!(
        folded(&[seen], &[felt]),
        [by(seen, &[SenseKind::Sight, SenseKind::Touch])]
    );
}

#[test]
fn colours_agree_only_when_alike() {
    let grey = Feature::Colour(PerceivedColour::from_srgb([0xc7, 0xc7, 0xbd]));
    let brown = Feature::Colour(PerceivedColour::from_srgb([0x9e, 0x6b, 0x3d]));
    let both = [SenseKind::Sight, SenseKind::Touch];

    assert_eq!(folded(&[grey], &[grey]), [by(grey, &both)]);
    assert_eq!(
        folded(&[grey], &[brown]),
        [
            by(grey, &[SenseKind::Sight]),
            by(brown, &[SenseKind::Touch])
        ]
    );
}
