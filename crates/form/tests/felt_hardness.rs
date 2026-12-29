//! Spec 0130, 3b.2 R5: a felt hardness is a band on the hardness scale
//! (`specs/0130-the-stone-thats-soft.md`).
//!
//! Written before the implementation. A band is held in tenths of the scale, so bounds that
//! round to the same tenth are the same band, and are compared exactly.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use form::{Feature, FeltHardness};

fn band(from: f64, to: f64) -> FeltHardness {
    FeltHardness::between(from, to).expect("test band is on the scale")
}

#[test]
fn a_band_is_between_two_points_on_the_scale() {
    let felt = band(4.0, 8.0);

    assert!((felt.from() - 4.0).abs() < 1e-9, "from {}", felt.from());
    assert!((felt.to() - 8.0).abs() < 1e-9, "to {}", felt.to());
    assert_eq!(
        band(0.0, 10.0),
        band(0.0, 10.0),
        "the whole scale is one band"
    );
    assert_eq!(band(1.04, 2.0), band(1.0, 2.0), "bounds are held in tenths");
    assert_ne!(band(0.0, 4.0), band(0.0, 8.0));
    assert_eq!(
        Feature::Hardness(band(0.0, 4.0)),
        Feature::Hardness(band(0.0, 4.0)),
        "a felt hardness is a feature"
    );
}

#[test]
fn a_band_off_the_scale_or_empty_is_refused() {
    assert_eq!(FeltHardness::between(-0.5, 4.0), None, "below the scale");
    assert_eq!(FeltHardness::between(8.0, 10.5), None, "above the scale");
    assert_eq!(FeltHardness::between(4.0, 4.0), None, "empty");
    assert_eq!(
        FeltHardness::between(4.0, 4.01),
        None,
        "empty once in tenths"
    );
    assert_eq!(FeltHardness::between(8.0, 4.0), None, "reversed");
    assert_eq!(FeltHardness::between(f64::NAN, 4.0), None, "not a number");
    assert_eq!(
        FeltHardness::between(0.0, f64::INFINITY),
        None,
        "not finite"
    );
}

#[test]
fn a_bands_middle_is_halfway() {
    assert!((band(4.0, 8.0).middle() - 6.0).abs() < 1e-9);
    assert!((band(0.0, 10.0).middle() - 5.0).abs() < 1e-9);
    assert!((band(8.0, 10.0).middle() - 9.0).abs() < 1e-9);
}
