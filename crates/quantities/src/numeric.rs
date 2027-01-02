//! Numeric helpers shared by the simulation's unit types.

/// `value` with `-0.0` replaced by `0.0`; every other value unchanged.
///
/// Unit types store this so that two zeros never differ in their bits (a later
/// `to_bits()`-based `Eq`/`Hash` must not see two zeros).
pub(crate) fn positive_zero(value: f64) -> f64 {
    value + 0.0
}

/// `value` held within the finite range: an overflow kept at the largest finite value of its
/// sign, a NaN taken as zero. For sums, products and quotients of finite values, which can
/// overflow but are otherwise exact.
pub(crate) fn finite(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(-f64::MAX, f64::MAX)
    }
}

#[cfg(test)]
#[path = "numeric.tests.rs"]
mod tests;
