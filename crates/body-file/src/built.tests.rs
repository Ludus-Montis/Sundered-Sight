use anatomy::Slider;
use quantities::{motion::Mass, spatial::WorldDistance};

use super::key;
use crate::biped;

fn built(sliders: &[(Slider, f64)]) -> anatomy::Body {
    let height = WorldDistance::from_metres(1.8).expect("a height");
    let mass = Mass::from_kilograms(80.0).expect("a mass");
    biped(height, mass, sliders).expect("the repository's biped builds")
}

#[test]
fn a_biped_asked_for_again_is_the_same() {
    assert_eq!(built(&[]), built(&[]));
}

#[test]
fn a_different_slider_is_a_different_biped() {
    assert_ne!(built(&[]), built(&[(Slider::LegLength, 1.1)]));
}

#[test]
fn keys_compare_exactly() {
    assert_eq!(key(1.8, 80.0, &[]), key(1.8, 80.0, &[]));
    assert_ne!(key(1.8, 80.0, &[]), key(1.8, 80.000_001, &[]));
    assert_ne!(
        key(1.8, 80.0, &[(Slider::LegLength, 1.0)]),
        key(1.8, 80.0, &[(Slider::LegLength, 1.1)])
    );
}
