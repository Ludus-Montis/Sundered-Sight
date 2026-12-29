//! Spec 0130, 3b.2 R5: a felt hardness is bands of a count, splitting the hardness scale
//! evenly (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3).
//!
//! Written before the implementation. A band is held in lowest terms, so the same stretch of
//! the scale is one band in any count; its bounds and middle are on the scale from 0 to 10,
//! for wording.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::num::NonZeroU16;

use form::{Feature, FeltHardness};

fn count(of: u16) -> NonZeroU16 {
    NonZeroU16::new(of).expect("test count is not zero")
}

fn bands(from: u16, to: u16, of: u16) -> FeltHardness {
    FeltHardness::bands(from, to, count(of)).expect("test bands are within their count")
}

fn assert_on_scale(found: f64, expected: f64) {
    assert!(
        (found - expected).abs() < 1e-9,
        "expected {expected}, got {found}"
    );
}

#[test]
fn a_band_is_bands_of_a_count() {
    let felt = bands(2, 3, 4);

    assert_on_scale(felt.from(), 5.0);
    assert_on_scale(felt.to(), 7.5);
    assert_on_scale(bands(0, 1, 1).to(), 10.0);
    assert_on_scale(bands(601, 602, 1000).from(), 6.01);
    assert_eq!(
        Feature::Hardness(bands(0, 1, 4)),
        Feature::Hardness(bands(0, 1, 4)),
        "a felt hardness is a feature"
    );
    assert_ne!(bands(0, 1, 4), bands(0, 2, 4));
}

#[test]
fn equal_bands_are_equal_in_any_count() {
    assert_eq!(bands(0, 1, 4), bands(0, 2, 8), "[0, 2.5) either way");
    assert_eq!(
        bands(1, 3, 4),
        bands(250, 750, 1000),
        "[2.5, 7.5) either way"
    );
    assert_eq!(bands(0, 2, 2), bands(0, 1, 1), "the whole scale");
    assert_ne!(bands(0, 1, 4), bands(0, 1, 5));
}

#[test]
fn a_band_past_its_count_or_empty_is_refused() {
    assert_eq!(FeltHardness::bands(3, 5, count(4)), None, "past the count");
    assert_eq!(FeltHardness::bands(2, 2, count(4)), None, "empty");
    assert_eq!(FeltHardness::bands(3, 1, count(4)), None, "reversed");
}

#[test]
fn a_bands_middle_is_halfway() {
    assert_on_scale(bands(0, 1, 4).middle(), 1.25);
    assert_on_scale(bands(1, 4, 4).middle(), 6.25);
    assert_on_scale(bands(0, 1, 1).middle(), 5.0);
}
