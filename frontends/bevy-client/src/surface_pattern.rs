//! The material of a drawn surface (spec 0130, 3b.3c), the terrain's today and an object's or
//! a body's later (#169): Bevy's standard one, its colour from each vertex as before, extended
//! by a fragment shader that draws each face's pattern from the four values `pattern` puts in
//! its UV channels. The shader is embedded in the binary, since the client has no assets folder
//! and releases ship none.

use bevy::{
    asset::embedded_asset,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

/// Where the embedded shader is found.
const SHADER: &str = "embedded://bevy_client/shaders/surface_pattern.wesl";

/// A surface's material: the standard one, extended by the pattern.
pub type SurfaceMaterial = ExtendedMaterial<StandardMaterial, SurfacePattern>;

/// What the pattern is tuned by, the same for every face; what differs from face to face comes
/// from the mesh. Field order must match `SurfacePattern` in the shader, as a test checks.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct SurfacePattern {
    /// Bumps per metre.
    #[uniform(100)]
    pub bump_frequency: f32,
    /// How strongly the speckle of coarseness shows.
    #[uniform(100)]
    pub grain_contrast: f32,
    /// The speckle's size in metres on the finest surface.
    #[uniform(100)]
    pub fine_grain: f32,
    /// The speckle's size in metres on the coarsest surface.
    #[uniform(100)]
    pub coarse_grain: f32,
    /// Where, in the speckle's noise from 0 to 1, a speck starts to show.
    #[uniform(100)]
    pub speckle_low: f32,
    /// Where it shows fully: the nearer to `speckle_low`, the sharper its edge.
    #[uniform(100)]
    pub speckle_high: f32,
    /// How far the relief bends the surface at full roughness.
    #[uniform(100)]
    pub relief_strength: f32,
    /// The perceptual roughness of the grippiest surface: its matte end.
    #[uniform(100)]
    pub matte: f32,
    /// The perceptual roughness of the slickest surface: its glossy end.
    #[uniform(100)]
    pub glossy: f32,
    /// How fine, in cells per pixel, a crease or speck gets before it starts to fade.
    #[uniform(100)]
    pub fade_from: f32,
    /// How fine it gets before it has faded out, so it never shimmers.
    #[uniform(100)]
    pub fade_to: f32,
}

impl Default for SurfacePattern {
    /// The spike's tuning (#147), its grain contrast lowered from 0.5 by eye (owner,
    /// 2026-12-31), so the relief leads.
    fn default() -> Self {
        Self {
            bump_frequency: 7.0,
            grain_contrast: 0.2,
            fine_grain: 0.02,
            coarse_grain: 0.16,
            speckle_low: 0.35,
            speckle_high: 0.65,
            relief_strength: 0.42,
            matte: 0.9,
            glossy: 0.12,
            fade_from: 0.5,
            fade_to: 1.2,
        }
    }
}

impl MaterialExtension for SurfacePattern {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// Registers the surface material and embeds its shader.
pub struct SurfacePatternPlugin;

impl Plugin for SurfacePatternPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/surface_pattern.wesl");
        app.add_plugins(MaterialPlugin::<SurfaceMaterial>::default());
    }
}

/// A surface's material, white so each vertex's colour shows as it is, tuned by `tuning`.
/// Its gloss comes from each face's slipperiness, in the shader.
pub fn surface_material(tuning: SurfacePattern) -> SurfaceMaterial {
    SurfaceMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            ..default()
        },
        extension: tuning,
    }
}

#[cfg(test)]
#[path = "surface_pattern.tests.rs"]
mod tests;
