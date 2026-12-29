// THROWAWAY until 3b.3's surface pattern: a spike showing three texture axes at once, each
// through its own PBR input (handoff, owner, 2026-12-29). Not yet wired into the game.
//! Surface axes test scene for Bevy 0.20.
//!
//! Lives at frontends/bevy-client/examples/surface_axes.rs, with the shader at
//! frontends/bevy-client/assets/shaders/surface_axes.wesl. Run it with:
//! cargo run -p bevy-client --example surface_axes
//!
//! Hold SPACE to rain. Release to let the objects dry. Press N to show the bent normals as
//! colour (a diagnostic).
//!
//! Eight spheres, every low/high combination:
//!   left pair / right pair   = slipperiness low / high
//!   left / right within pair = coarseness low / high
//!   bottom / top row         = roughness low / high

use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::*,
    shader::ShaderRef,
};

const SHADER_PATH: &str = "shaders/surface_axes.wesl";

pub type SurfaceMaterial = ExtendedMaterial<StandardMaterial, SurfaceAxes>;

/// All values are 0..1 unless noted. Field order must match the shader.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct SurfaceAxes {
    /// Smooth to rough: bump strength.
    #[uniform(100)]
    pub roughness: f32,
    /// Fine to coarse: speckle size.
    #[uniform(100)]
    pub coarseness: f32,
    /// Grippy to slick: gloss.
    #[uniform(100)]
    pub slipperiness: f32,
    /// Dry to wet. Driven by the environment, not authored per material.
    #[uniform(100)]
    pub wetness: f32,
    /// How much the material darkens when wet (soil ~1, metal or glass ~0).
    #[uniform(100)]
    pub porosity: f32,
    /// How strongly the speckle shows.
    #[uniform(100)]
    pub grain_contrast: f32,
    /// Bumps per world unit (not 0..1).
    #[uniform(100)]
    pub bump_frequency: f32,
    /// Offsets the pattern so that identical materials do not look cloned.
    #[uniform(100)]
    pub seed: f32,
    /// Diagnostic: 1 shows the bent normal as colour instead of lighting it (press N).
    #[uniform(100)]
    pub show_normals: f32,
}

impl Default for SurfaceAxes {
    fn default() -> Self {
        Self {
            roughness: 0.5,
            coarseness: 0.5,
            slipperiness: 0.3,
            wetness: 0.0,
            porosity: 0.8,
            grain_contrast: 0.5,
            bump_frequency: 7.0,
            seed: 0.0,
            show_normals: 0.0,
        }
    }
}

impl MaterialExtension for SurfaceAxes {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }
}

/// Local weather, 0..1 each. Set this per area in the real game.
#[derive(Resource, Default)]
struct Weather {
    rain: f32,
    heat: f32,
    wind: f32,
}

/// Advances wetness by `dt` seconds. `exposure` is 0 under cover, 1 in the open.
fn step_wetness(wetness: f32, weather: &Weather, exposure: f32, dt: f32) -> f32 {
    let rain = weather.rain * exposure;
    let gain = rain * 0.4;
    let dry = (1.0 - rain) * (0.05 + 0.15 * weather.heat + 0.1 * weather.wind);
    (wetness + (gain - dry) * dt).clamp(0.0, 1.0)
}

#[derive(Component)]
struct Spin;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, MaterialPlugin::<SurfaceMaterial>::default()))
        .init_resource::<Weather>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (rain_input, update_wetness, toggle_normals, spin).chain(),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let sphere = meshes.add(Sphere::new(1.0).mesh().uv(64, 32));

    for i in 0..8u32 {
        let coarse = (i & 1) as f32;
        let slick = ((i >> 1) & 1) as f32;
        let rough = ((i >> 2) & 1) as f32;
        let column = (i & 3) as f32;

        commands.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(materials.add(SurfaceMaterial {
                base: StandardMaterial {
                    base_color: Color::srgb(0.5, 0.5, 0.5),
                    ..default()
                },
                extension: SurfaceAxes {
                    roughness: rough,
                    coarseness: coarse,
                    slipperiness: slick,
                    seed: i as f32,
                    ..default()
                },
            })),
            Transform::from_xyz((column - 1.5) * 2.4, (rough - 0.5) * 2.4, 0.0),
            Spin,
        ));
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 8_000.0,
            ..default()
        },
        Transform::from_xyz(-4.0, 6.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Without something to reflect, gloss barely shows.
    // Swap this gradient for a real environment map when you have one.
    let mut sky = EnvironmentMapLight::hemispherical_gradient(
        &mut images,
        Color::srgb(0.75, 0.85, 1.0),
        Color::srgb(0.55, 0.55, 0.55),
        Color::srgb(0.12, 0.10, 0.08),
    );
    sky.intensity = 1_000.0;

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 9.5).looking_at(Vec3::ZERO, Vec3::Y),
        sky,
    ));
}

fn rain_input(keys: Res<ButtonInput<KeyCode>>, mut weather: ResMut<Weather>) {
    weather.rain = if keys.pressed(KeyCode::Space) {
        1.0
    } else {
        0.0
    };
}

fn update_wetness(
    time: Res<Time>,
    weather: Res<Weather>,
    surfaces: Query<&MeshMaterial3d<SurfaceMaterial>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    for handle in &surfaces {
        // Read first, so unchanged materials are not re-uploaded every frame.
        let Some(current) = materials.get(&handle.0).map(|m| m.extension.wetness) else {
            continue;
        };
        let next = step_wetness(current, &weather, 1.0, time.delta_secs());
        if next != current {
            // `mut` is needed where get_mut returns a guard, not a plain &mut.
            if let Some(mut material) = materials.get_mut(&handle.0) {
                material.extension.wetness = next;
            }
        }
    }
}

/// Diagnostic: N shows every sphere's bent normal as colour, or lights them again.
fn toggle_normals(
    keys: Res<ButtonInput<KeyCode>>,
    surfaces: Query<&MeshMaterial3d<SurfaceMaterial>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    if !keys.just_pressed(KeyCode::KeyN) {
        return;
    }
    for handle in &surfaces {
        if let Some(mut material) = materials.get_mut(&handle.0) {
            let shown = material.extension.show_normals;
            material.extension.show_normals = 1.0 - shown;
        }
    }
}

/// Slow rotation: shows that the pattern is fixed to the object, and makes
/// highlights slide over the bumps.
fn spin(time: Res<Time>, mut query: Query<&mut Transform, With<Spin>>) {
    for mut transform in &mut query {
        transform.rotate_y(0.25 * time.delta_secs());
    }
}
