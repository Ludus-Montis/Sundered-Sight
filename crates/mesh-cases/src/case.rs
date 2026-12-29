use form::{RegionIndex, SampledVolume, sample_spacing};
use quantities::spatial::{WorldBounds, WorldCoordinate, WorldPosition};

use crate::{
    colours::{EARTH, STONE},
    sampling::volume,
    shapes::{Fill, Point, Srgb, sample},
};

/// A benchmark terrain: what every mesher on trial meshes and is checked against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// Spec 0003's room, as `game` builds it: a floor, walls, two steps and a soil bed. Its
    /// edges sit on the sample grid: the best case.
    Room,
    /// Rolling hills with a ramp on them, and a rock mound with a tunnel through it: natural
    /// terrain, with slopes and edges off the grid, and a cave.
    Hills,
    /// A gyroid in a 7 m cube: a surface through nearly every cell, the worst case.
    Gyroid,
    /// One region of open air: no surface.
    Air,
    /// One region of solid rock: no surface.
    Solid,
}

impl Case {
    /// Every case, in the order benchmarks report them.
    pub const ALL: [Case; 5] = [
        Case::Room,
        Case::Hills,
        Case::Gyroid,
        Case::Air,
        Case::Solid,
    ];

    /// Its name, as a benchmark reports it.
    pub fn name(self) -> &'static str {
        match self {
            Case::Room => "room",
            Case::Hills => "hills",
            Case::Gyroid => "gyroid",
            Case::Air => "air",
            Case::Solid => "solid",
        }
    }

    /// Its regions' sampled volumes, in index order: those sight would send for its fills'
    /// extent, grown by one sample on its low side as sight grows it, or region (0, 0, 0)
    /// alone for the cases with no surface.
    ///
    /// Cost: 20³ samples a region, each against every fill; built once per benchmark.
    pub fn regions(self) -> Vec<SampledVolume> {
        let fills = self.fills();
        let regions = match self.extent() {
            Some((min, max)) => covering(min, max),
            None => vec![RegionIndex { x: 0, y: 0, z: 0 }],
        };
        regions
            .into_iter()
            .filter_map(|region| volume(&fills, region))
            .collect()
    }

    /// The sharp corners its surface has on the sample grid, where a mesher that keeps sharp
    /// features puts a vertex: the room's steps, its bed and its outer walls' tops.
    pub fn sharp_corners(self) -> Vec<WorldPosition> {
        let points: &[Point] = match self {
            Case::Room => &[
                [6.0, 4.0, 0.5],
                [7.0, 2.0, 1.0],
                [2.0, 5.0, 0.25],
                [4.0, 5.0, 0.25],
                [2.0, 6.0, 0.25],
                [4.0, 6.0, 0.25],
                [0.0, 0.0, 2.0],
                [10.0, 0.0, 2.0],
                [0.0, 8.0, 2.0],
                [10.0, 8.0, 2.0],
            ],
            Case::Hills | Case::Gyroid | Case::Air | Case::Solid => &[],
        };
        points.iter().filter_map(|&p| position(p)).collect()
    }

    /// The true signed distance and colour at `p`, unclamped: what a mesh is checked against.
    pub(crate) fn truth(self, p: Point) -> (f64, Option<Srgb>) {
        sample(&self.fills(), p, f64::INFINITY)
    }

    /// Where its fills are, if it has a surface.
    fn extent(self) -> Option<(Point, Point)> {
        match self {
            Case::Room => Some(([0.0, 0.0, -0.5], [10.0, 8.0, 2.0])),
            Case::Hills => Some(([0.5, 0.5, -0.5], [15.5, 11.5, 2.5])),
            Case::Gyroid => Some(([0.5, 0.5, 0.5], [7.5, 7.5, 7.5])),
            Case::Air | Case::Solid => None,
        }
    }

    fn fills(self) -> Vec<Fill> {
        let solid = |min, max, colour| Fill::Box { min, max, colour };
        match self {
            Case::Room => crate::room::fills(),
            Case::Hills => vec![
                Fill::Hills {
                    min: [0.5, 0.5, -0.5],
                    max: [15.5, 11.5, 1.5],
                    colour: EARTH,
                },
                Fill::Ramp {
                    min: [2.0, 2.0, 0.0],
                    max: [8.0, 4.0, 2.5],
                    colour: EARTH,
                },
                solid([9.0, 5.0, -0.5], [14.0, 10.0, 2.5], STONE),
                Fill::Carve {
                    min: [8.5, 7.0, 0.25],
                    max: [14.5, 8.0, 1.4],
                },
            ],
            Case::Gyroid => vec![Fill::Gyroid {
                min: [0.5, 0.5, 0.5],
                max: [7.5, 7.5, 7.5],
                colour: STONE,
            }],
            Case::Air => Vec::new(),
            Case::Solid => vec![solid([-10.0; 3], [10.0; 3], STONE)],
        }
    }
}

/// The regions covering `min` to `max`, grown by one sample on the low side as sight grows
/// its extent, so a face on the low edge is seen.
fn covering(min: Point, max: Point) -> Vec<RegionIndex> {
    let step = sample_spacing().metres();
    let (Some(low), Some(high)) = (position(min.map(|v| v - step)), position(max)) else {
        return Vec::new();
    };
    WorldBounds::new(low, high).map_or_else(|_| Vec::new(), RegionIndex::covering)
}

pub(crate) fn position([x, y, z]: Point) -> Option<WorldPosition> {
    let c = |m| WorldCoordinate::from_metres(m).ok();
    Some(WorldPosition::new(c(x)?, c(y)?, c(z)?))
}
