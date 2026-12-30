//! What each face of a region is drawn with (spec 0130, 3b.3c settled points 1 and 2): the
//! four values of what it is taken to be like, carried to the terrain's shader in the mesh's
//! two UV channels. `UV_0` holds roughness and coarseness, `UV_1` slipperiness and hardness;
//! `terrain_pattern.wesl` reads them back in that order. A UV channel, not an attribute of its
//! own, so Bevy's own vertex shader carries them (#163).

use form::Feature;

use crate::{known::Known, looks::Looks};

/// The middle of a scale: what a property a surface isn't taken to have is drawn at.
const UNKNOWN: f32 = 0.5;

/// A region's faces' values, four vertices a quad, as the mesh's two UV channels.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pattern {
    /// Roughness and coarseness.
    pub uv_0: Vec<[f32; 2]>,
    /// Slipperiness and hardness.
    pub uv_1: Vec<[f32; 2]>,
}

/// What each quad `looks` gives is drawn with: the substance `known` holds at its centre, by
/// the ping's order, else its look as sight made it out.
///
/// Cost: one reading found a quad, as [`Known::at`] costs; two buffers of 8 bytes a vertex.
/// Only when a region is drawn, or a change touches it.
pub fn pattern(looks: &Looks, known: &Known) -> Pattern {
    let mut drawn = Pattern::default();
    for quad in 0.. {
        let Some(centre) = looks.centre(quad) else {
            break;
        };
        let [roughness, coarseness, slipperiness, hardness] =
            values(known.substance_at(centre, looks.at(quad * 2)));
        drawn.uv_0.extend([[roughness, coarseness]; 4]);
        drawn.uv_1.extend([[slipperiness, hardness]; 4]);
    }
    drawn
}

/// Roughness, coarseness, slipperiness and hardness: each the middle of its bands in
/// `substance`, or the middle of its scale if it has none. Colour isn't drawn here.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a fraction from 0 to 1, which f32 holds closely enough to draw"
)]
fn values(substance: &[Feature]) -> [f32; 4] {
    let mut values = [UNKNOWN; 4];
    for &feature in substance {
        let (at, bands) = match feature {
            Feature::Roughness(bands) => (0, bands),
            Feature::Coarseness(bands) => (1, bands),
            Feature::Slipperiness(bands) => (2, bands),
            Feature::Hardness(bands) => (3, bands),
            Feature::Colour(_) => continue,
        };
        if let Some(value) = values.get_mut(at) {
            *value = bands.middle() as f32;
        }
    }
    values
}
