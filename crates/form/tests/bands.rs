//! Spec 0130, 3b.2 R5: where a sense placed a property is bands of a count, splitting the
//! property's range evenly (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3).
//!
//! Written before the implementation. Bands are held in lowest terms, so the same stretch of
//! the range is one value in any count; their bounds and middle are fractions of the range,
//! from 0 to 1, whatever the property's own scale.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::num::NonZeroU16;

use form::{Bands, Feature, Property};

fn count(of: u16) -> NonZeroU16 {
    NonZeroU16::new(of).expect("test count is not zero")
}

fn bands(from: u16, to: u16, of: u16) -> Bands {
    Bands::new(from, to, count(of)).expect("test bands are within their count")
}

fn assert_fraction(found: f64, expected: f64) {
    assert!(
        (found - expected).abs() < 1e-12,
        "expected {expected}, got {found}"
    );
}

#[test]
fn bands_are_some_of_a_count() {
    let placed = bands(2, 3, 4);

    assert_fraction(placed.from(), 0.5);
    assert_fraction(placed.to(), 0.75);
    assert_fraction(bands(0, 1, 1).to(), 1.0);
    assert_fraction(bands(601, 602, 1000).from(), 0.601);
    assert_eq!(
        Feature::Banded(Property::Hardness, bands(0, 1, 4)),
        Feature::Banded(Property::Hardness, bands(0, 1, 4)),
        "bands are what a hardness feature holds"
    );
    assert_ne!(bands(0, 1, 4), bands(0, 2, 4));
}

#[test]
fn equal_bands_are_equal_in_any_count() {
    assert_eq!(
        bands(0, 1, 4),
        bands(0, 2, 8),
        "the first quarter either way"
    );
    assert_eq!(
        bands(1, 3, 4),
        bands(250, 750, 1000),
        "the middle half either way"
    );
    assert_eq!(bands(0, 2, 2), bands(0, 1, 1), "the whole range");
    assert_ne!(bands(0, 1, 4), bands(0, 1, 5));
}

#[test]
fn bands_past_their_count_or_empty_are_refused() {
    assert_eq!(Bands::new(3, 5, count(4)), None, "past the count");
    assert_eq!(Bands::new(2, 2, count(4)), None, "empty");
    assert_eq!(Bands::new(3, 1, count(4)), None, "reversed");
}

#[test]
fn the_middle_is_halfway() {
    assert_fraction(bands(0, 1, 4).middle(), 0.125);
    assert_fraction(bands(1, 4, 4).middle(), 0.625);
    assert_fraction(bands(0, 1, 1).middle(), 0.5);
}

// Spec 0130, 3b.3b R18: bands fit a range they overlap, edges not counting (settled point 4).

#[test]
fn bands_fit_a_range_they_overlap() {
    let second_of_four = bands(1, 2, 4); // 0.25 to 0.5
    assert!(second_of_four.fits(0.0, 1.0), "within the whole scale");
    assert!(second_of_four.fits(0.4, 0.9), "overlapping its top");
    assert!(second_of_four.fits(0.1, 0.3), "overlapping its bottom");
    assert!(second_of_four.fits(0.3, 0.4), "holding the range");
    assert!(!second_of_four.fits(0.5, 1.0), "touching its top edge only");
    assert!(
        !second_of_four.fits(0.0, 0.25),
        "touching its bottom edge only"
    );
    assert!(!second_of_four.fits(0.6, 0.8), "beyond it");
}
