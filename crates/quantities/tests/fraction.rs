//! Spec 0006, 3a.3 R8: a fraction, from 0 to 1 (`specs/0006-the-split.md`).
//!
//! Written before the implementation. Values are exactly representable, so they are
//! compared exactly.
#![expect(
    clippy::float_cmp,
    reason = "expected values are chosen to be exactly representable"
)]

use quantities::fraction::{Fraction, FractionError};

#[test]
fn a_fraction_is_from_zero_to_one() {
    for value in [0.0, 0.25, 0.5, 1.0] {
        assert_eq!(Fraction::new(value).map(Fraction::value), Ok(value));
    }
    assert_eq!(Fraction::ZERO.value(), 0.0);
    assert_eq!(Fraction::ONE.value(), 1.0);
}

#[test]
fn a_fraction_outside_zero_to_one_is_refused() {
    assert_eq!(Fraction::new(-0.25), Err(FractionError::OutOfRange));
    assert_eq!(Fraction::new(1.5), Err(FractionError::OutOfRange));
    assert_eq!(Fraction::new(f64::NAN), Err(FractionError::NotFinite));
    assert_eq!(Fraction::new(f64::INFINITY), Err(FractionError::NotFinite));
}
