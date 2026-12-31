use form::{
    APRON, EntryIndex, Feature, Palette, PerceivedColour, RegionIndex, SAMPLES_PER_SIDE,
    SampledVolume, VolumeSample, sample_spacing,
};
use quantities::spatial::SurfaceDistance;

use crate::shapes::{Fill, Srgb, sample};

/// `region`'s sampled volume, its apron included, sampled from `fills` as the world samples
/// its terrain and sight sees it: in `read_block`'s order, z fastest, then y, then x, each
/// solid sample seen in its colour through the region's palette, air as nothing made out.
/// `None` only if the region lies past the world's limit.
///
/// Cost: one sample of every fill at each of the region's 20³ points; each colour's palette
/// entry is found once and remembered, as cases hold only a few colours.
pub(crate) fn volume(fills: &[Fill], region: RegionIndex) -> Option<SampledVolume> {
    let min = region.sampled_bounds().ok()?.min();
    let spacing = sample_spacing().metres();
    let side = u32::try_from(SAMPLES_PER_SIDE + 2 * APRON).ok()?;
    let along = |start: f64, i: u32| start + f64::from(i) * spacing;
    let mut samples = Vec::new();
    let mut entries = Entries::new();
    for i in 0..side {
        for j in 0..side {
            for k in 0..side {
                let p = [
                    along(min.x.metres(), i),
                    along(min.y.metres(), j),
                    along(min.z.metres(), k),
                ];
                let (distance, colour) = sample(fills, p, spacing);
                let distance = SurfaceDistance::from_metres(distance).ok()?;
                let colour = colour.filter(|_| distance.is_solid());
                let entry = entries.entry(colour)?;
                samples.push(VolumeSample { distance, entry });
            }
        }
    }
    SampledVolume::new(region, samples, entries.palette).ok()
}

/// A region's palette as it is built, and the entry each colour already has.
struct Entries {
    palette: Palette,
    known: Vec<(Srgb, EntryIndex)>,
}

impl Entries {
    fn new() -> Self {
        Self {
            palette: Palette::new(),
            known: Vec::new(),
        }
    }

    /// The entry for a sample seen in `colour`, or nothing made out for none.
    fn entry(&mut self, colour: Option<Srgb>) -> Option<EntryIndex> {
        let Some(colour) = colour else {
            return Some(EntryIndex::NOTHING);
        };
        if let Some(&(_, index)) = self.known.iter().find(|(known, _)| *known == colour) {
            return Some(index);
        }
        let feature = Feature::Colour(PerceivedColour::from_srgb(colour));
        let index = self.palette.entry_for(&[feature]).ok()?;
        self.known.push((colour, index));
        Some(index)
    }
}
