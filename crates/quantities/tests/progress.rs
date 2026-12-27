//! Spec 0006, 3a.3 R8: progress, from 0 to 1 (`specs/0006-the-split.md`).
//!
//! Written before the implementation. Values are exactly representable, so they are
//! compared exactly.
#![expect(
    clippy::float_cmp,
    reason = "expected values are chosen to be exactly representable"
)]

use quantities::progress::{Progress, ProgressError};

#[test]
fn progress_is_from_zero_to_one() {
    for value in [0.0, 0.25, 0.5, 1.0] {
        assert_eq!(Progress::new(value).map(Progress::value), Ok(value));
    }
    assert_eq!(Progress::NONE.value(), 0.0);
    assert_eq!(Progress::COMPLETE.value(), 1.0);
}

#[test]
fn progress_outside_zero_to_one_is_refused() {
    assert_eq!(Progress::new(-0.25), Err(ProgressError::OutOfRange));
    assert_eq!(Progress::new(1.5), Err(ProgressError::OutOfRange));
    assert_eq!(Progress::new(f64::NAN), Err(ProgressError::NotFinite));
    assert_eq!(Progress::new(f64::INFINITY), Err(ProgressError::NotFinite));
}
