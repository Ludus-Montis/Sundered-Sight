use std::sync::Arc;

use form::{Look, PlaceForm, RegionIndex, SampledVolume, VolumeSample, sample_spacing};
use game_sim::{
    materials::{AppearanceId, MaterialId, Materials},
    terrain::{Terrain, TerrainRevision, TerrainSample},
};
use observation::Noticed;
use quantities::spatial::{WorldBounds, WorldPosition};

/// What one observer's sight has seen of the terrain: the revision it last reported, so it
/// looks again only when the terrain changes (Decision 0108-4), and a buffer it reads each
/// region into, reused from region to region.
///
/// Sight's own until #110 (3b.1) splits terrain sensing from sight. The revision, the buffer,
/// coverage and reading belong to any sense that perceives terrain shape, such as
/// echolocation; only reach, resolution and what each sample becomes ([`look_of`]) are
/// sight's. A second terrain sense uses that split, not a copy of this.
pub(crate) struct TerrainSight {
    /// The terrain's revision at the last report, or `None` before the first look.
    reported: Option<TerrainRevision>,
    /// Where a region's samples are read, before they become a volume.
    buffer: Vec<TerrainSample>,
}

impl TerrainSight {
    /// Sight that has seen no terrain yet: its first look sees all of it.
    pub(crate) fn new() -> Self {
        Self {
            reported: None,
            buffer: Vec::new(),
        }
    }

    // THROWAWAY until 4: sight sees all the terrain, exactly; slice 4 limits it to what is in
    // view, and resamples at its acuity instead of needing the terrain's own spacing.
    //
    /// Every region of the terrain, if it changed since the last report (or this is the first
    /// look); none otherwise. Terrain stored at another spacing than sight's isn't seen.
    ///
    /// Cost: one comparison on a quiet tick. On a change, one block read per region (20³
    /// samples) and one volume allocated per region; the read buffer is reused.
    pub(crate) fn places(&mut self, terrain: &Terrain, materials: &Materials) -> Vec<Noticed> {
        let revision = terrain.revision();
        if self.reported == Some(revision) || terrain.spacing() != sample_spacing() {
            return Vec::new();
        }
        self.reported = Some(revision);
        let Some(extent) = terrain.extent() else {
            return Vec::new();
        };
        let looks = StandInLooks::of(materials);
        RegionIndex::covering(grown_on_its_low_side(extent))
            .into_iter()
            .filter_map(|region| self.volume(terrain, &looks, region))
            .map(|volume| Noticed::Place(PlaceForm::Region(Arc::new(volume))))
            .collect()
    }

    /// The volume sight sees of `region`, or `None` if it reaches past the world limit.
    fn volume(
        &mut self,
        terrain: &Terrain,
        looks: &StandInLooks,
        region: RegionIndex,
    ) -> Option<SampledVolume> {
        let bounds = region.sampled_bounds().ok()?;
        terrain.read_block(bounds, &mut self.buffer).ok()?;
        let samples = self
            .buffer
            .iter()
            .map(|sample| VolumeSample {
                distance: sample.distance,
                look: looks.of_material(sample.material),
            })
            .collect();
        SampledVolume::new(region, samples).ok()
    }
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

// THROWAWAY until 3b.1 PR 3: sight reports the appearance's colour as a feature, in its
// region's palette (Decision 0110-1).
/// How a material looks to sight, so material never leaves sight (spec 0130, R7): the
/// game's own earth appearance (`sundered_sight:earth`, Decision 0109-3) looks `Earthy`, any
/// other `Stony`.
/// The game's own earth appearance, by its full label.
const EARTH: &str = "sundered_sight:earth";

struct StandInLooks<'a> {
    materials: &'a Materials,
    /// The `earth` appearance, found once per look rather than once per sample.
    earth: Option<AppearanceId>,
}

impl<'a> StandInLooks<'a> {
    fn of(materials: &'a Materials) -> Self {
        let earth = materials.appearance_named(EARTH);
        Self { materials, earth }
    }

    /// The look of `material`; none in open air, or for an id the table didn't issue.
    /// Cost: one indexed lookup and one comparison.
    fn of_material(&self, material: Option<MaterialId>) -> Option<Look> {
        let appearance = self.materials.material(material?)?.appearance;
        Some(if Some(appearance) == self.earth {
            Look::Earthy
        } else {
            Look::Stony
        })
    }
}
