use form::{EntryIndex, Palette, RegionIndex, SampledVolume, VolumeSample};
use quantities::spatial::SurfaceDistance;

use super::CellVertices;
use crate::field::Field;

/// Region (0, 0, 0), solid below a flat top at `top` metres.
fn floor(top: f64) -> SampledVolume {
    let mut samples = Vec::new();
    for _ in 0..20 {
        for _ in 0..20 {
            for k in 0..20_u32 {
                let z = -0.5 + f64::from(k) * 0.25;
                let distance = SurfaceDistance::from_metres(z - top).expect("finite");
                let entry = EntryIndex::NOTHING;
                samples.push(VolumeSample { distance, entry });
            }
        }
    }
    SampledVolume::new(RegionIndex { x: 0, y: 0, z: 0 }, samples, Palette::new())
        .expect("every sample")
}

#[test]
fn a_flat_top_crosses_one_layer_of_the_regions_cells() {
    // 1.1 m lies between samples 6 (1.0 m) and 7 (1.25 m): only the layer of cells from 6
    // is crossed, and a region keeps cells 1 to 17 across, the ones its own edges touch.
    let volume = floor(1.1);
    let cells = CellVertices::of(&Field::new(&volume), [-0.5; 3], 0.25);
    assert_eq!(cells.len(), 17 * 17);
}
