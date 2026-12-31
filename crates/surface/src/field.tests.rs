use form::{EntryIndex, Palette, RegionIndex, SampledVolume, VolumeSample};
use quantities::spatial::SurfaceDistance;

use super::*;

/// Region (0, 0, 0), every sample at `distance`, except one at `odd` if given.
fn volume(distance: f64, odd: Option<f64>) -> SampledVolume {
    let sample = |metres: f64| {
        let distance = SurfaceDistance::from_metres(metres).expect("finite");
        VolumeSample {
            distance,
            entry: EntryIndex::NOTHING,
        }
    };
    let mut samples = vec![sample(distance); SIDE * SIDE * SIDE];
    if let (Some(odd), Some(first)) = (odd, samples.first_mut()) {
        *first = sample(odd);
    }
    SampledVolume::new(RegionIndex { x: 0, y: 0, z: 0 }, samples, Palette::new())
        .expect("every sample")
}

#[test]
fn a_field_of_only_air_or_only_solid_has_no_surface() {
    assert!(!has_surface(&volume(0.25, None)), "all air");
    assert!(!has_surface(&volume(-0.25, None)), "all solid");
}

#[test]
fn one_sample_of_the_other_kind_gives_it_a_surface() {
    assert!(has_surface(&volume(0.25, Some(-0.1))), "one solid in air");
    assert!(has_surface(&volume(-0.25, Some(0.1))), "one air in solid");
    assert!(has_surface(&volume(0.25, Some(0.0))), "zero is solid");
}
