use super::*;
use crate::colours::{EARTH, STONE};

const TOLERANCE: f64 = 1e-9;

#[test]
fn a_box_is_negative_inside_and_exact_outside() {
    let (min, max) = ([0.0, 0.0, 0.0], [2.0, 2.0, 2.0]);
    assert!((box_distance([1.0, 1.0, 1.0], min, max) + 1.0).abs() < TOLERANCE);
    assert!((box_distance([3.0, 1.0, 1.0], min, max) - 1.0).abs() < TOLERANCE);
    assert!((box_distance([3.0, 3.0, 1.0], min, max) - 2.0_f64.sqrt()).abs() < TOLERANCE);
}

#[test]
fn a_carve_opens_what_it_covers() {
    let fills = [
        Fill::Box {
            min: [0.0, 0.0, 0.0],
            max: [4.0, 4.0, 4.0],
            colour: STONE,
        },
        Fill::Carve {
            min: [1.0, 1.0, 1.0],
            max: [3.0, 3.0, 3.0],
        },
    ];
    let (distance, colour) = sample(&fills, [2.0, 2.0, 2.0], 0.25);
    assert!(distance > 0.0, "open in the carve");
    assert_eq!(colour, None);
    let (distance, colour) = sample(&fills, [0.5, 2.0, 2.0], 0.25);
    assert!(distance < 0.0, "solid around it");
    assert_eq!(colour, Some(STONE));
}

#[test]
fn a_ramp_rises_along_x() {
    let ramp = [Fill::Ramp {
        min: [0.0, 0.0, 0.0],
        max: [4.0, 2.0, 2.0],
        colour: EARTH,
    }];
    let solid = |x: f64, z: f64| sample(&ramp, [x, 1.0, z], f64::INFINITY).0 < 0.0;
    assert!(
        solid(1.0, 0.4) && !solid(1.0, 0.6),
        "half a metre up at 1 m"
    );
    assert!(
        solid(3.0, 1.4) && !solid(3.0, 1.6),
        "a metre and a half up at 3 m"
    );
}
