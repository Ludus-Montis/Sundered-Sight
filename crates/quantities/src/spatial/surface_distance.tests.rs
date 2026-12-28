use super::SurfaceDistance;
use crate::progress::Progress;

#[test]
fn negative_zero_is_stored_as_zero() {
    let zero = SurfaceDistance::from_metres(-0.0).expect("zero is finite");
    assert!(zero.metres().is_sign_positive());
}

#[test]
fn toward_holds_its_result_between_the_ends_when_rounding_would_overflow() {
    let largest = SurfaceDistance::from_metres(f64::MAX).expect("finite");
    let tenth = Progress::new(0.1).expect("a progress");
    let blended = largest.toward(largest, tenth).metres();
    assert!(blended.is_finite() && blended <= f64::MAX, "{blended}");
}

#[test]
fn min_keeps_either_when_they_are_equal() {
    let a = SurfaceDistance::from_metres(0.5).expect("finite");
    assert_eq!(a.min(a), a);
}
