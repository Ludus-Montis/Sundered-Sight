//! The terrain's material (spec 0130, 3b.3c): Bevy's standard one, its colour from each vertex
//! as before, extended by a fragment shader that draws each face's pattern from the four values
//! `pattern` puts in its UV channels. The shader is embedded in the binary, since the client
//! has no assets folder and releases ship none.

use bevy::{
    asset::embedded_asset,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

/// Where the embedded shader is found.
const SHADER: &str = "embedded://bevy_client/shaders/terrain_pattern.wesl";

/// The terrain's material: the standard one, extended by the pattern.
pub type TerrainMaterial = ExtendedMaterial<StandardMaterial, TerrainPattern>;

/// What the pattern is tuned by, the same for every face; what differs from face to face comes
/// from the mesh. Field order must match `TerrainPattern` in the shader.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct TerrainPattern {
    /// Bumps per metre.
    #[uniform(100)]
    pub bump_frequency: f32,
    /// How strongly the speckle of coarseness shows.
    #[uniform(100)]
    pub grain_contrast: f32,
}

impl Default for TerrainPattern {
    /// The spike's bump frequency (#147), and its grain contrast lowered from 0.5 by eye
    /// (owner, 2026-12-31), so the relief leads.
    fn default() -> Self {
        Self {
            bump_frequency: 7.0,
            grain_contrast: 0.2,
        }
    }
}

impl MaterialExtension for TerrainPattern {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// Registers the terrain's material and embeds its shader.
pub struct TerrainPatternPlugin;

impl Plugin for TerrainPatternPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/terrain_pattern.wesl");
        app.add_plugins(MaterialPlugin::<TerrainMaterial>::default());
    }
}

/// The terrain's material, white so each vertex's colour shows as it is, tuned by `tuning`.
pub fn terrain_material(tuning: TerrainPattern) -> TerrainMaterial {
    TerrainMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.95,
            ..default()
        },
        extension: tuning,
    }
}

#[cfg(test)]
#[path = "terrain_pattern.tests.rs"]
mod tests;
