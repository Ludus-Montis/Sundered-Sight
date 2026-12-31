//! The material of a drawn surface (spec 0130, 3b.3c), the terrain's today and an object's or
//! a body's later (#169): Bevy's standard one, its colour from each vertex as before, extended
//! by a fragment shader that draws each face's pattern from its look's values, read by the
//! index `pattern` puts in its UV channel from a storage buffer of every look's values
//! (Decision 0169-7). The shader is embedded in the binary, since the client has no assets
//! folder and releases ship none.

use bevy::{
    asset::embedded_asset,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin},
    prelude::*,
    render::{
        render_resource::{AsBindGroup, ShaderType},
        storage::ShaderBuffer,
    },
    shader::ShaderRef,
};

/// Where the embedded shader is found.
const SHADER: &str = "embedded://bevy_client/shaders/surface_pattern.wesl";

/// A surface's material: the standard one, extended by the pattern.
pub type SurfaceMaterial = ExtendedMaterial<StandardMaterial, SurfacePattern>;

/// A surface's pattern: how it is tuned, the same for every face, and every look's values, by
/// index, which each face's index reads (Decision 0169-7).
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct SurfacePattern {
    /// How the pattern is tuned.
    #[uniform(100)]
    pub tuning: PatternTuning,
    /// Every look's values, as [`crate::LookValues`] holds them.
    #[storage(101, read_only)]
    pub looks: Handle<ShaderBuffer>,
}

/// What the pattern is tuned by, the same for every face; what differs from face to face comes
/// from its look. Field order must match `PatternTuning` in the shader, as a test checks.
#[derive(ShaderType, Reflect, Debug, Clone, Copy, PartialEq)]
pub struct PatternTuning {
    /// Bumps per metre.
    pub bump_frequency: f32,
    /// How strongly the speckle of coarseness shows.
    pub grain_contrast: f32,
    /// The speckle's size in metres on the finest surface.
    pub fine_grain: f32,
    /// The speckle's size in metres on the coarsest surface.
    pub coarse_grain: f32,
    /// Where, in the speckle's noise from 0 to 1, a speck starts to show.
    pub speckle_low: f32,
    /// Where it shows fully: the nearer to `speckle_low`, the sharper its edge.
    pub speckle_high: f32,
    /// How far the relief bends the surface at full roughness.
    pub relief_strength: f32,
    /// The perceptual roughness of the grippiest surface: its matte end.
    pub matte: f32,
    /// The perceptual roughness of the slickest surface: its glossy end.
    pub glossy: f32,
    /// How fine, in cells per pixel, a crease or speck gets before it starts to fade.
    pub fade_from: f32,
    /// How fine it gets before it has faded out, so it never shimmers.
    pub fade_to: f32,
}

impl Default for PatternTuning {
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

/// A surface's material, white so each vertex's colour shows as it is, tuned by `tuning`, its
/// faces' values read from `looks`. Its gloss comes from each face's slipperiness, in the
/// shader.
pub fn surface_material(tuning: PatternTuning, looks: Handle<ShaderBuffer>) -> SurfaceMaterial {
    SurfaceMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            ..default()
        },
        extension: SurfacePattern { tuning, looks },
    }
}

#[cfg(test)]
#[path = "surface_pattern.tests.rs"]
mod tests;
