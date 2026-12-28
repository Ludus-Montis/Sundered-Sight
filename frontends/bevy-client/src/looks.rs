//! How each look is coloured: one flat colour each, until 3b.1's appearance (Decision 0021-3).

use form::Look;

/// A look's colour, linear red, green and blue.
pub(crate) fn look_colour(look: Look) -> [f32; 3] {
    match look {
        Look::Earthy => [0.62, 0.42, 0.24],
        Look::Stony => [0.78, 0.78, 0.74],
    }
}

#[cfg(test)]
#[path = "looks.tests.rs"]
mod tests;
