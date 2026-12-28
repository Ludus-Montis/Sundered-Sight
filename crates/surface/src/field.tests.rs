use form::{Look, RegionIndex, SampledVolume, VolumeSample};
use quantities::spatial::SurfaceDistance;

use super::*;

/// Region (0, 0, 0), every sample at `distance`, except one at `odd` if given.
fn volume(distance: f64, odd: Option<f64>) -> SampledVolume {
    let sample = |metres: f64| {
        let distance = SurfaceDistance::from_metres(metres).expect("finite");
        VolumeSample {
            distance,
            look: distance.is_solid().then_some(Look::Stony),
        }
    };
    let mut samples = vec![sample(distance); SIDE * SIDE * SIDE];
    if let (Some(odd), Some(first)) = (odd, samples.first_mut()) {
        *first = sample(odd);
    }
    SampledVolume::new(RegionIndex { x: 0, y: 0, z: 0 }, samples).expect("every sample")
}

#[test]
fn a_field_of_only_air_or_only_solid_has_no_surface() {
    assert!(!Field::new(&volume(0.25, None)).has_surface(), "all air");
    assert!(!Field::new(&volume(-0.25, None)).has_surface(), "all solid");
}

#[test]
fn one_sample_of_the_other_kind_gives_it_a_surface() {
    assert!(
        Field::new(&volume(0.25, Some(-0.1))).has_surface(),
        "one solid in air"
    );
    assert!(
        Field::new(&volume(-0.25, Some(0.1))).has_surface(),
        "one air in solid"
    );
    assert!(
        Field::new(&volume(0.25, Some(0.0))).has_surface(),
        "zero is solid"
    );
}
