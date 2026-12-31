//! What each face of a region is drawn with (spec 0130, 3b.3c settled point 2; Decision
//! 0130-10): the four values of its look, as sight made it out, carried to the terrain's shader
//! in the mesh's two UV channels. `UV_0` holds roughness and coarseness, `UV_1` slipperiness and hardness;
//! `surface_pattern.wesl` reads them back in that order. A UV channel, not an attribute of its
//! own, so Bevy's own vertex shader carries them (#163).

use form::{EntryIndex, Feature, Palette, Property};

/// The middle of a scale: what a property a look doesn't show is drawn at.
const UNKNOWN: f32 = 0.5;

/// A region's faces' values, four vertices a quad, as the mesh's two UV channels.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Pattern {
    /// Roughness and coarseness.
    pub(crate) uv_0: Vec<[f32; 2]>,
    /// Slipperiness and hardness.
    pub(crate) uv_1: Vec<[f32; 2]>,
}

/// What each quad is drawn with: the values of its look, `quads`' entries of `palette`, in
/// the mesh's order; the middle of each scale for nothing made out.
///
/// Cost: one look read a quad; two buffers of 8 bytes a vertex, only when a region is meshed.
pub(crate) fn pattern(palette: &Palette, quads: &[EntryIndex]) -> Pattern {
    let mut drawn = Pattern {
        uv_0: Vec::with_capacity(quads.len() * 4),
        uv_1: Vec::with_capacity(quads.len() * 4),
    };
    for &entry in quads {
        let look = palette.features(entry).unwrap_or(&[]);
        let [roughness, coarseness, slipperiness, hardness] = values(look);
        drawn.uv_0.extend([[roughness, coarseness]; 4]);
        drawn.uv_1.extend([[slipperiness, hardness]; 4]);
    }
    drawn
}

/// Roughness, coarseness, slipperiness and hardness: each the middle of its bands in `look`, or
/// the middle of its scale if it has none. Colour isn't drawn here.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a fraction from 0 to 1, which f32 holds closely enough to draw"
)]
fn values(look: &[Feature]) -> [f32; 4] {
    let mut values = [UNKNOWN; 4];
    for &feature in look {
        let (at, bands) = match feature {
            Feature::Banded(property, bands) => (slot(property), bands),
            Feature::Colour(_) => continue,
        };
        if let Some(value) = values.get_mut(at) {
            *value = bands.middle() as f32;
        }
    }
    values
}

/// Where `property`'s value goes among the four the shader reads: `UV_0` roughness and
/// coarseness, `UV_1` slipperiness and hardness. The one place a property meets the shader
/// (Decision 0169-1); a fifth needs a channel of its own (#169, fix 9).
fn slot(property: Property) -> usize {
    match property {
        Property::Roughness => 0,
        Property::Coarseness => 1,
        Property::Slipperiness => 2,
        Property::Hardness => 3,
    }
}
