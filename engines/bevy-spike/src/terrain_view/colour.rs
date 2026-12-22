use game_sim::terrain::{Material, Surface};
use quantities::spatial::WorldCoordinate;

/// A colour in sRGB, each channel from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
}

/// The elevations drawn darkest and lightest; tops beyond them are shaded as the nearer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shading {
    pub lowest: WorldCoordinate,
    pub highest: WorldCoordinate,
}

/// How light the lowest top is drawn, as a share of its material's full colour.
const DARKEST: f32 = 0.45;

/// The colour of a tile whose highest surface is `top`: its material's colour, lighter the
/// higher it stands within `shading`.
pub fn tile_colour(top: Surface, shading: Shading) -> Rgb {
    let base = material_colour(top.material);
    let lightness = DARKEST + (1.0 - DARKEST) * height_within(top.elevation, shading);
    Rgb {
        red: base.red * lightness,
        green: base.green * lightness,
        blue: base.blue * lightness,
    }
}

fn material_colour(material: Material) -> Rgb {
    match material {
        Material::Soil => Rgb {
            red: 0.62,
            green: 0.42,
            blue: 0.24,
        },
        Material::Rock => Rgb {
            red: 0.78,
            green: 0.78,
            blue: 0.74,
        },
    }
}

/// Where `elevation` sits from `shading.lowest` (0) to `shading.highest` (1), clamped.
fn height_within(elevation: WorldCoordinate, shading: Shading) -> f32 {
    let span = shading.highest.metres() - shading.lowest.metres();
    if span <= 0.0 {
        return 1.0;
    }
    ((elevation.metres() - shading.lowest.metres()) / span).clamp(0.0, 1.0) as f32
}

#[cfg(test)]
#[path = "colour.tests.rs"]
mod tests;
