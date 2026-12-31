use super::SampledVolume;
use crate::{EntryIndex, Palette, RegionIndex, VolumeSample};
use quantities::spatial::SurfaceDistance;

fn solid() -> SampledVolume {
    let sample = VolumeSample {
        distance: SurfaceDistance::from_metres(-1.0).expect("finite"),
        entry: EntryIndex::NOTHING,
    };
    let samples = vec![sample; 20 * 20 * 20];
    SampledVolume::new(RegionIndex { x: 0, y: 0, z: 0 }, samples, Palette::new())
        .expect("every sample")
}

#[test]
fn an_index_past_the_volume_on_any_axis_is_none() {
    let volume = solid();
    assert!(volume.get(19, 19, 19).is_some(), "the last sample");
    assert_eq!(volume.get(20, 0, 0), None, "past the last x");
    assert_eq!(volume.get(0, 20, 0), None, "past the last y");
    assert_eq!(
        volume.get(0, 0, 20),
        None,
        "past the last z, not the next column's first"
    );
}
