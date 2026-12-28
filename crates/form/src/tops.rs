use quantities::spatial::{WorldCoordinate, WorldPosition};

use crate::{
    sampled_volume::SampledVolume,
    spacing::{APRON, SAMPLES_PER_SIDE, SPACING_METRES, along},
    top::Top,
};

const OWNED: std::ops::Range<usize> = APRON..APRON + SAMPLES_PER_SIDE; // steps 2..18

impl SampledVolume {
    /// Every place in the cells that start at its own samples where solid gives way to open
    /// air going up, in order of x, then y, then z. The cell from its last sample to the
    /// apron above is its own; the one from the apron below to its first sample is the region
    /// below's, so no top on a boundary is found twice (Decision 0108-1).
    ///
    /// Cost: one check per owned cell (16³), linear in its samples; allocates the list.
    pub fn tops(&self) -> Vec<Top> {
        let Ok(bounds) = self.region().sampled_bounds() else {
            return Vec::new();
        };
        let mut tops = Vec::new();
        for i in OWNED {
            for j in OWNED {
                self.column_tops(bounds.min(), (i, j), &mut tops);
            }
        }
        tops
    }

    fn column_tops(&self, min: WorldPosition, (i, j): (usize, usize), tops: &mut Vec<Top>) {
        for k in OWNED {
            // the cell k → k + 1 is this region's own
            let (Some(below), Some(above)) = (self.get(i, j, k), self.get(i, j, k + 1)) else {
                continue;
            };
            if !below.distance.is_solid() || above.distance.is_solid() {
                continue;
            }
            let Some(look) = below.look else { continue }; // a solid sample with no look: skip
            let (low, high) = (below.distance.metres(), above.distance.metres());
            // `high - low` is positive here, so the division is safe; the rise is 0 to 1.
            let rise = -low / (high - low);
            let z = along(min.z.metres(), k) + rise * SPACING_METRES;
            let coordinate = |metres| WorldCoordinate::from_metres(metres).ok();
            let at = (
                coordinate(along(min.x.metres(), i)),
                coordinate(along(min.y.metres(), j)),
                coordinate(z),
            );
            if let (Some(x), Some(y), Some(z)) = at {
                tops.push(Top {
                    at: WorldPosition::new(x, y, z),
                    look,
                });
            }
        }
    }
}
