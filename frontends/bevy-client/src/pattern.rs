//! What each face of a surface is drawn with (spec 0130, 3b.3c settled point 2; Decisions
//! 0130-10, 0169-7): the values of its look, as sight made it out, held once a look in
//! [`LookValues`], which the surface's shader reads from a storage buffer by index. Each vertex
//! carries only its look's index, as `UV_0`'s first value: a UV channel, not an attribute of
//! its own, so Bevy's own vertex shader carries it (#163). A new property widens a look's
//! values, never the vertex.

use std::collections::BTreeMap;

use bevy::prelude::Resource;
use form::{EntryIndex, Feature, Palette, Property};

/// The middle of a scale: what a property a look doesn't show is drawn at.
const UNKNOWN: f32 = 0.5;

/// One look's values as the shader reads them, in the order of `LookValues` in
/// `surface_pattern.wesl`: roughness, coarseness, slipperiness, hardness, as [`slot`] places
/// each property. 16 bytes, as a storage buffer holds them.
pub type Values = [f32; 4];

/// The values of every look drawn so far, by index: one entry for each different set of
/// values, shared by every surface, so looks drawn alike share one. Index 0 is a look of
/// nothing shown, every value the middle of its scale, so the buffer is never empty.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct LookValues {
    /// Each set of values held, by its bits, and its index.
    indices: BTreeMap<[u32; 4], u32>,
    /// Each set of values, by index: what the storage buffer holds.
    values: Vec<Values>,
}

impl Default for LookValues {
    fn default() -> Self {
        let mut looks = LookValues {
            indices: BTreeMap::new(),
            values: Vec::new(),
        };
        looks.index_for([UNKNOWN; 4]);
        looks
    }
}

impl LookValues {
    /// The index of `look`'s values, held from now on if they are new.
    ///
    /// Cost: O(f + log l) over its f features and l looks held; a new look pushes 16 bytes.
    pub fn index_of(&mut self, look: &[Feature]) -> u32 {
        self.index_for(values(look))
    }

    /// The index of `values`, held from now on if they are new.
    pub fn index_for(&mut self, values: Values) -> u32 {
        let key = values.map(f32::to_bits);
        if let Some(&index) = self.indices.get(&key) {
            return index;
        }
        // Past 2^24 looks an index no longer rounds back exactly from `UV_0`, and past u32::MAX
        // the last index is reused: neither is reached, as each is a different look made out.
        let index = u32::try_from(self.values.len()).unwrap_or(u32::MAX);
        self.values.push(values);
        self.indices.insert(key, index);
        index
    }

    /// Every look's values, by index: what the shader's storage buffer holds.
    pub fn values(&self) -> &[Values] {
        &self.values
    }
}

/// Each quad's look index, as the mesh's `UV_0`: `quads`' entries of `palette`, in the mesh's
/// order, four vertices a quad, their values held in `looks`.
///
/// Cost: one look indexed a quad, as [`LookValues::index_of`] says; one buffer of 8 bytes a
/// vertex, only when a region is meshed.
pub(crate) fn pattern(
    palette: &Palette,
    quads: &[EntryIndex],
    looks: &mut LookValues,
) -> Vec<[f32; 2]> {
    let mut drawn = Vec::with_capacity(quads.len() * 4);
    for &entry in quads {
        let look = palette.features(entry).unwrap_or(&[]);
        drawn.extend([[as_uv(looks.index_of(look)), 0.0]; 4]);
    }
    drawn
}

/// A look's index as a UV value, which the shader rounds back.
#[expect(
    clippy::cast_precision_loss,
    reason = "an index below 2^24, which f32 holds exactly: millions of looks"
)]
fn as_uv(index: u32) -> f32 {
    index as f32
}

/// Roughness, coarseness, slipperiness and hardness: each the middle of its bands in `look`, or
/// the middle of its scale if it has none. Colour isn't drawn here.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a fraction from 0 to 1, which f32 holds closely enough to draw"
)]
fn values(look: &[Feature]) -> Values {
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

/// Where `property`'s value goes in a look's [`Values`], as the shader's `LookValues` lists
/// them. The one place a property meets the shader (Decision 0169-1); a fifth widens `Values`
/// and `LookValues` by one, and its draw.
fn slot(property: Property) -> usize {
    match property {
        Property::Roughness => 0,
        Property::Coarseness => 1,
        Property::Slipperiness => 2,
        Property::Hardness => 3,
    }
}

#[cfg(test)]
#[path = "pattern.tests.rs"]
mod tests;
