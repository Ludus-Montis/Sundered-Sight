use std::sync::Arc;

use form::{
    EntryIndex, Feature, Palette, PlaceForm, RegionIndex, SampledVolume, VolumeSample,
    sample_spacing,
};
use game_sim::{
    materials::MaterialId,
    terrain::{Terrain, TerrainRevision, TerrainSample},
};
use observation::Noticed;
use quantities::spatial::{WorldBounds, WorldPosition};

/// What one observer's sense of terrain has seen of it, for any sense that perceives terrain
/// shape (#110, Decision 0110-1): the revision it last reported, so it looks again only when
/// the terrain changes (Decision 0108-4); a buffer each region is read into; and the palette
/// entry each material was seen as in the region being read. Both are reused from region to
/// region. Reach, resolution and what a sample is made out as are each sense's own: a second
/// terrain sense, such as echolocation, uses this, not a copy of it.
pub(crate) struct RegionWatch {
    /// The terrain's revision at the last report, or `None` before the first look.
    reported: Option<TerrainRevision>,
    /// Where a region's samples are read, before they become a volume.
    buffer: Vec<TerrainSample>,
    /// The palette entry each material was seen as in the region being read.
    known: Vec<(Option<MaterialId>, EntryIndex)>,
}

impl RegionWatch {
    /// A watch that has seen no terrain yet: its first look sees all of it.
    pub(crate) fn new() -> Self {
        Self {
            reported: None,
            buffer: Vec::new(),
            known: Vec::new(),
        }
    }

    // THROWAWAY until 4: every terrain sense reaches the whole terrain; slice 4 gives each its
    // reach (sight's view, echolocation's range), from the creature's `SenseAbility` for it.
    //
    /// Every region of the terrain, if it changed since the last report (or this is the first
    /// look); none otherwise. Each sample is seen as `made_out_of` its material: a sense's
    /// features for it, asked once per material in each region.
    ///
    /// Cost: one comparison on a quiet tick. On a change, one block read per region (20³
    /// samples), a lookup per sample among the region's few materials, and one volume, one
    /// palette and one feature list per material allocated per region; the buffers are reused.
    pub(crate) fn places(
        &mut self,
        terrain: &Terrain,
        mut made_out_of: impl FnMut(Option<MaterialId>) -> Vec<Feature>,
    ) -> Vec<Noticed> {
        let revision = terrain.revision();
        if self.reported == Some(revision) {
            return Vec::new();
        }
        self.reported = Some(revision);
        let Some(extent) = terrain.extent() else {
            return Vec::new();
        };
        RegionIndex::covering(grown_on_its_low_side(extent))
            .into_iter()
            .filter_map(|region| self.volume(terrain, region, &mut made_out_of))
            .map(|volume| Noticed::Place(PlaceForm::Region(Arc::new(volume))))
            .collect()
    }

    /// The volume seen of `region`, or `None` if it reaches past the world limit.
    fn volume(
        &mut self,
        terrain: &Terrain,
        region: RegionIndex,
        made_out_of: &mut impl FnMut(Option<MaterialId>) -> Vec<Feature>,
    ) -> Option<SampledVolume> {
        let bounds = region.sampled_bounds().ok()?;
        terrain.read_block(bounds, &mut self.buffer).ok()?;
        let mut palette = Palette::new();
        self.known.clear();
        let mut samples = Vec::with_capacity(self.buffer.len());
        for sample in &self.buffer {
            let entry = entry_for(&mut self.known, &mut palette, sample.material, made_out_of)?;
            samples.push(VolumeSample {
                distance: sample.distance,
                entry,
            });
        }
        SampledVolume::new(region, samples, palette).ok()
    }
}

/// The entry of `palette` that `material` is made out as: one already found in this region,
/// or the entry for what `made_out_of` makes of it, remembered in `known`.
///
/// `None` only if the palette is full, which a region can't reach: it holds one entry per
/// distinct material among its 20³ samples, and nothing made out, far below 65,536.
fn entry_for(
    known: &mut Vec<(Option<MaterialId>, EntryIndex)>,
    palette: &mut Palette,
    material: Option<MaterialId>,
    made_out_of: &mut impl FnMut(Option<MaterialId>) -> Vec<Feature>,
) -> Option<EntryIndex> {
    if let Some(&(_, entry)) = known.iter().find(|(known, _)| *known == material) {
        return Some(entry);
    }
    let entry = palette.entry_for(&made_out_of(material)).ok()?;
    known.push((material, entry));
    Some(entry)
}

/// `extent` grown by one sample on its low side, so a face on its low edge is seen
/// (Decision 0108-4). At the world limit nothing lies below, so the extent is kept.
fn grown_on_its_low_side(extent: WorldBounds) -> WorldBounds {
    let (min, step) = (extent.min(), sample_spacing());
    let lowered = (
        min.x.lower_by(step),
        min.y.lower_by(step),
        min.z.lower_by(step),
    );
    let (Ok(x), Ok(y), Ok(z)) = lowered else {
        return extent;
    };
    WorldBounds::new(WorldPosition::new(x, y, z), extent.max()).unwrap_or(extent)
}
