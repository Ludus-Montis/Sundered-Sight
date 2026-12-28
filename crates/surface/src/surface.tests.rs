use super::{SPLITS, cut};
use crate::vector::{cross, normalised, sub};

#[test]
fn a_quad_either_cut_would_suit_is_cut_across_corners_0_and_2() {
    // Corner 1 is raised, so the quad folds a little. Both cuts keep their triangles facing
    // its way; across 1 and 3 they agree with its normal a shade more, but 0 and 2 suffice.
    let corners = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.2],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    let [a, b, c, d] = corners;
    let normal = normalised(cross(sub(c, a), sub(d, b))).expect("a quad with area");
    assert_eq!(cut(corners, normal), SPLITS[0]);
}
