// THROWAWAY until 3b.1: what things look like, from materials as data, replaces these
// stand-in colours (Decision 0021-3).
//! How each look is coloured: one flat colour each.

use bevy::color::{Color, ColorToComponents};
use form::Look;

/// A look's colour as sRGB red, green and blue, as it is picked and shown.
fn srgb(look: Look) -> [f32; 3] {
    match look {
        Look::Earthy => [0.62, 0.42, 0.24],
        Look::Stony => [0.78, 0.78, 0.74],
    }
}

/// A look's colour as a vertex's RGBA, opaque. Linear light, which is what Bevy reads a
/// vertex colour as: the sRGB numbers given straight would show far too pale.
pub(crate) fn vertex_colour(look: Look) -> [f32; 4] {
    let [red, green, blue] = srgb(look);
    Color::srgb(red, green, blue).to_linear().to_f32_array()
}

#[cfg(test)]
#[path = "looks.tests.rs"]
mod tests;
