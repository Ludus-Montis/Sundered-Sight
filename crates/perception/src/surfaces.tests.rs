//! Spec 0130, 3b.3b settled point 9: a contact meets the look of the believed solid sample
//! nearest it, within one spacing; on a tie, the first in x, then y, then z.
use std::num::NonZeroU16;

use form::{
    Bands, EntryIndex, Feature, Palette, Property, RegionIndex, SampledVolume, VolumeSample,
};
use quantities::spatial::{SurfaceDistance, WorldCoordinate, WorldPosition};

use super::*;

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let coordinate = |m| WorldCoordinate::from_metres(m).expect("a coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

/// A look told apart by its hardness band, `index` of 4.
fn look(index: u16) -> Vec<Feature> {
    let four = NonZeroU16::new(4).expect("not zero");
    vec![Feature::Banded(
        Property::Hardness,
        Bands::new(index, index + 1, four).expect("within 4"),
    )]
}

/// Region (0, 0, 0), open air made out as look 0 everywhere but where `solid` gives a look.
fn volume(solid: impl Fn(f64, f64, f64) -> Option<u16>) -> SampledVolume {
    let mut palette = Palette::new();
    let entries = (0..4)
        .map(|index| palette.entry_for(&look(index)).expect("room"))
        .collect::<Vec<EntryIndex>>();
    let distance = |metres| SurfaceDistance::from_metres(metres).expect("finite");
    let mut samples = Vec::new();
    let origin = |index: u32| -0.5 + 0.25 * f64::from(index);
    for i in 0..20 {
        for j in 0..20 {
            for k in 0..20 {
                let sample = match solid(origin(i), origin(j), origin(k)) {
                    Some(index) => VolumeSample {
                        distance: distance(-0.125),
                        entry: entries[usize::from(index)],
                    },
                    None => VolumeSample {
                        distance: distance(0.125),
                        entry: entries[0],
                    },
                };
                samples.push(sample);
            }
        }
    }
    let region = RegionIndex { x: 0, y: 0, z: 0 };
    SampledVolume::new(region, samples, palette).expect("every sample")
}

fn near(volume: &SampledVolume, at: WorldPosition) -> Option<Vec<Feature>> {
    let surfaces = Surfaces {
        volumes: vec![(volume.region(), volume)],
    };
    surfaces
        .solid_nearest(at)
        .map(|(_, features)| features.to_vec())
}

/// Whether `sample` is the point `(x, y, z)`, in metres.
fn is(sample: [f64; 3], point: [f64; 3]) -> bool {
    sample
        .iter()
        .zip(point)
        .all(|(held, at)| (held - at).abs() < 1e-9)
}

#[test]
fn the_nearest_solid_sample_is_met() {
    // Solid at (1, 2, 1), 0.1 m off, as look 2, and at (1, 1.75, 1), 0.15 m off, as look 3.
    let two = volume(|x, y, z| {
        if is([x, y, z], [1.0, 2.0, 1.0]) {
            Some(2)
        } else if is([x, y, z], [1.0, 1.75, 1.0]) {
            Some(3)
        } else {
            None
        }
    });
    assert_eq!(near(&two, at(1.0, 1.9, 1.0)), Some(look(2)), "the nearer");
    assert_eq!(
        near(&two, at(1.0, 1.875, 1.0)),
        Some(look(3)),
        "on a tie, the first in x, y, z order"
    );
}

#[test]
fn open_air_and_samples_past_a_spacing_are_not_met() {
    // Open air made out at (1, 1.75, 1), 0.05 m off; solid as look 2 at (1, 2, 1), 0.2 m off.
    let wall = volume(|x, y, z| is([x, y, z], [1.0, 2.0, 1.0]).then_some(2));
    assert_eq!(
        near(&wall, at(1.0, 1.8, 1.0)),
        Some(look(2)),
        "solid, not the air"
    );
    assert_eq!(
        near(&wall, at(1.0, 1.6, 1.0)),
        None,
        "0.4 m off, past a spacing"
    );
}
