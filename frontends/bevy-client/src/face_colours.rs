//! The colour each face is drawn in: what its region's palette says sight made out there, as
//! linear light, or a loud magenta for nothing made out (spec 0130, settled point 9).

use form::{EntryIndex, Feature, Palette};

/// What a face made out as nothing is drawn in: magenta, as in a missing texture, so it
/// can't pass for content. Linear light, opaque.
const NOTHING_DISCERNED: [f32; 4] = [1.0, 0.0, 1.0, 1.0];

/// One region's face colours: each palette entry's colour as a vertex colour, worked out
/// once per entry rather than once per face.
pub(crate) struct FaceColours<'a> {
    palette: &'a Palette,
    known: Vec<(EntryIndex, [f32; 4])>,
}

impl<'a> FaceColours<'a> {
    /// The colours of faces in the region whose palette is `palette`.
    pub(crate) fn of(palette: &'a Palette) -> Self {
        Self {
            palette,
            known: Vec::new(),
        }
    }

    /// The vertex colour of a face made out as `entry`: its entry's colour, linear and opaque, or
    /// magenta for nothing made out.
    ///
    /// Cost: a lookup among the region's few entries; each entry's colour is converted once.
    pub(crate) fn colour(&mut self, entry: EntryIndex) -> [f32; 4] {
        if let Some(&(_, colour)) = self.known.iter().find(|(known, _)| *known == entry) {
            return colour;
        }
        let colour = colour_in(self.palette, entry);
        self.known.push((entry, colour));
        colour
    }
}

/// The colour `palette` gives `entry`, or magenta if it holds none.
fn colour_in(palette: &Palette, entry: EntryIndex) -> [f32; 4] {
    let colour = palette.features(entry).and_then(|features| {
        features.iter().find_map(|feature| match feature {
            Feature::Colour(colour) => Some(*colour),
            Feature::Hardness(_)
            | Feature::Roughness(_)
            | Feature::Coarseness(_)
            | Feature::Slipperiness(_) => None,
        })
    });
    colour.map_or(NOTHING_DISCERNED, |colour| {
        let [red, green, blue] = colour.linear_rgb();
        [red, green, blue, 1.0]
    })
}
