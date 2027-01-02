use super::{finite, positive_zero};

#[test]
fn negative_zero_becomes_positive_zero() {
    assert_eq!(positive_zero(-0.0).to_bits(), 0.0_f64.to_bits());
}

#[test]
fn positive_zero_is_kept() {
    assert_eq!(positive_zero(0.0).to_bits(), 0.0_f64.to_bits());
}

#[test]
fn every_other_value_passes_through_unchanged() {
    let values = [
        1.0,
        -1.0,
        5e-324,
        -5e-324,
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
        1e9,
        -1e9,
        f64::MAX,
        f64::MIN,
    ];

    for value in values {
        assert_eq!(
            positive_zero(value).to_bits(),
            value.to_bits(),
            "{value:e} changed"
        );
    }
}

#[test]
fn finite_holds_overflow_at_the_largest_value() {
    assert_eq!(finite(f64::INFINITY).to_bits(), f64::MAX.to_bits());
    assert_eq!(finite(f64::NEG_INFINITY).to_bits(), f64::MIN.to_bits());
}

#[test]
fn finite_takes_nan_as_zero() {
    assert_eq!(finite(f64::NAN).to_bits(), 0.0_f64.to_bits());
}

#[test]
fn finite_keeps_every_finite_value() {
    for value in [0.0, 1.5, -2.25, f64::MAX, f64::MIN, 5e-324] {
        assert_eq!(
            finite(value).to_bits(),
            value.to_bits(),
            "{value:e} changed"
        );
    }
}
