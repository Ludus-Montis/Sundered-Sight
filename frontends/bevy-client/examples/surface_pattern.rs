//! The terrain's pattern, to tune by eye (spec 0130, 3b.3c settled point 4): six slabs drawn
//! with the terrain's own material, soft, firm and hard (rows, bottom to top) by smooth and
//! rough (columns), each a little coarse and grippy, as grey stone is. The pattern is anchored
//! in world space, as the terrain's is, so the slabs stay still and the light circles them,
//! sliding highlights over the relief.
//!
//! `cargo run -p bevy-client --example surface_pattern`

use bevy::{prelude::*, render::storage::ShaderBuffer};
use bevy_client::{
    LookValues, PatternTuning, SurfaceMaterial, SurfacePatternPlugin, surface_material,
};

/// Hardness from soft to hard, a row each, and roughness from smooth to rough, a column each.
const HARDNESS: [f32; 3] = [0.125, 0.5, 0.875];
const ROUGHNESS: [f32; 2] = [0.2, 0.8];
/// As grey stone looks: fine-ish and grippy.
const COARSENESS: f32 = 0.375;
const SLIPPERINESS: f32 = 0.125;

#[derive(Component)]
struct Circling;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, SurfacePatternPlugin))
        .add_systems(Startup, setup)
        .add_systems(Update, circle)
        .run();
}

/// A slab 1.6 m by 1.6 m, 0.4 m deep, each vertex carrying the index of its look's values, as
/// the terrain's do (Decision 0169-7).
fn slab(index: u32) -> Mesh {
    let mut mesh = Mesh::from(Cuboid::new(1.6, 1.6, 0.4));
    let vertices = mesh.count_vertices();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[index as f32, 0.0]; vertices]);
    mesh
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    // Each slab's values, as roughness, coarseness, slipperiness, hardness, held by index.
    let mut looks = LookValues::default();
    let mut slabs = Vec::new();
    for (row, &hardness) in HARDNESS.iter().enumerate() {
        for (column, &roughness) in ROUGHNESS.iter().enumerate() {
            let index = looks.index_for([roughness, COARSENESS, SLIPPERINESS, hardness]);
            slabs.push((column as f32 * 2.0 - 1.0, row as f32 * 2.0 - 2.0, index));
        }
    }
    let values = buffers.add(ShaderBuffer::from(looks.values().to_vec()));
    let mut material = surface_material(PatternTuning::default(), values);
    material.base.base_color = Color::srgb_u8(0xc7, 0xc7, 0xbd);
    let material = materials.add(material);
    for (x, y, index) in slabs {
        commands.spawn((
            Mesh3d(meshes.add(slab(index))),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(x, y, 0.0),
        ));
    }
    commands.spawn((
        DirectionalLight {
            illuminance: 8_000.0,
            ..default()
        },
        Transform::from_xyz(-4.0, 6.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
        Circling,
    ));
    // Without something to reflect, gloss barely shows (the spike's sky).
    let mut sky = EnvironmentMapLight::hemispherical_gradient(
        &mut images,
        Color::srgb(0.75, 0.85, 1.0),
        Color::srgb(0.55, 0.55, 0.55),
        Color::srgb(0.12, 0.10, 0.08),
    );
    sky.intensity = 1_000.0;
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
        sky,
    ));
}

/// The light circles slowly, so highlights slide over the relief.
fn circle(time: Res<Time>, mut lights: Query<&mut Transform, With<Circling>>) {
    let angle = 0.3 * time.elapsed_secs();
    for mut transform in &mut lights {
        *transform = Transform::from_xyz(6.0 * angle.cos(), 4.0, 6.0 * angle.sin() + 4.0)
            .looking_at(Vec3::ZERO, Vec3::Y);
    }
}
