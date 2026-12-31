//! The pattern's tuning: named, the same in the shader as in Rust, and drawing as the spike was
//! tuned until someone tunes it (spec 0130, 3b.3c; the owner, 2026-12-31).

use bevy::reflect::structs::Struct;

use super::SurfacePattern;

/// The shader, as the binary embeds it.
const SHADER: &str = include_str!("shaders/surface_pattern.wesl");

/// The field names of the shader's `SurfacePattern`, in order.
fn shader_fields() -> Vec<&'static str> {
    let body = SHADER
        .split("struct SurfacePattern {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .expect("the shader declares SurfacePattern");
    body.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .filter_map(|line| line.split(':').next())
        .map(str::trim)
        .collect()
}

#[test]
fn the_shader_and_the_material_name_the_same_fields_in_order() {
    let tuning = SurfacePattern::default();
    let fields = (0..tuning.field_len())
        .filter_map(|at| tuning.name_at(at))
        .collect::<Vec<_>>();

    assert_eq!(shader_fields(), fields);
}

#[test]
fn the_defaults_draw_as_the_spike_was_tuned() {
    let tuning = SurfacePattern::default();

    assert_eq!((tuning.bump_frequency, tuning.grain_contrast), (7.0, 0.2));
    assert_eq!((tuning.fine_grain, tuning.coarse_grain), (0.02, 0.16));
    assert_eq!((tuning.speckle_low, tuning.speckle_high), (0.35, 0.65));
    assert_eq!(tuning.relief_strength, 0.42);
    assert_eq!((tuning.matte, tuning.glossy), (0.9, 0.12));
    assert_eq!((tuning.fade_from, tuning.fade_to), (0.5, 1.2));
}
