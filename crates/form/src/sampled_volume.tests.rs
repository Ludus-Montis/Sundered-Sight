use super::SampledVolume;
use crate::{Look, RegionIndex, VolumeSample};
use quantities::spatial::SurfaceDistance;

fn solid() -> SampledVolume {
    let sample = VolumeSample {
        distance: SurfaceDistance::from_metres(-1.0).expect("finite"),
        look: Some(Look::Stony),
    };
    SampledVolume::new(RegionIndex { x: 0, y: 0, z: 0 }, vec![sample; 18 * 18 * 18])
        .expect("every sample")
}

#[test]
fn an_index_past_the_volume_on_any_axis_is_none() {
    let volume = solid();
    assert!(volume.get(17, 17, 17).is_some(), "the last sample");
    assert_eq!(volume.get(18, 0, 0), None, "past the last x");
    assert_eq!(volume.get(0, 18, 0), None, "past the last y");
    assert_eq!(
        volume.get(0, 0, 18),
        None,
        "past the last z, not the next column's first"
    );
}
