//! Numeric helpers shared by the simulation's unit types.

/// `value` with `-0.0` replaced by `0.0`; every other value unchanged.
///
/// Unit types store this so that two zeros never differ in their bits (a later
/// `to_bits()`-based `Eq`/`Hash` must not see two zeros).
pub(crate) fn positive_zero(value: f64) -> f64 {
    value + 0.0
}

#[cfg(test)]
#[path = "numeric.tests.rs"]
mod tests;
