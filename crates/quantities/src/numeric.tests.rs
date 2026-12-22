use super::positive_zero;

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
