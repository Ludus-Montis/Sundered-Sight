// THROWAWAY until 3b.3's surface pattern: a spike showing three texture axes at once, each
// through its own PBR input (handoff, owner, 2026-12-29). Not yet wired into the game.
// Surface axes for Bevy 0.20 (WESL). Put in assets/shaders/surface_axes.wesl
//
// Each axis writes to its own PBR input, so all of them stay visible at once:
//   coarseness   -> base colour  (speckle size)
//   roughness    -> normal       (bump strength)
//   slipperiness -> perceptual_roughness (gloss, inverted)
//   wetness      -> darkens colour, raises gloss, softens bumps, in patches

import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions::get_world_from_local,
};

// Field order must match SurfaceAxes in surface_axes.rs. 8 x f32 = 32 bytes.
struct SurfaceAxes {
    roughness: f32,
    coarseness: f32,
    slipperiness: f32,
    wetness: f32,
    porosity: f32,
    grain_contrast: f32,
    bump_frequency: f32,
    seed: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> axes: SurfaceAxes;

fn hash31(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}

fn value_noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let x00 = mix(hash31(i), hash31(i + vec3<f32>(1.0, 0.0, 0.0)), u.x);
    let x10 = mix(hash31(i + vec3<f32>(0.0, 1.0, 0.0)), hash31(i + vec3<f32>(1.0, 1.0, 0.0)), u.x);
    let x01 = mix(hash31(i + vec3<f32>(0.0, 0.0, 1.0)), hash31(i + vec3<f32>(1.0, 0.0, 1.0)), u.x);
    let x11 = mix(hash31(i + vec3<f32>(0.0, 1.0, 1.0)), hash31(i + vec3<f32>(1.0, 1.0, 1.0)), u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

fn bump_height(p: vec3<f32>) -> f32 {
    return value_noise(p) + 0.4 * value_noise(p * 2.1 + 17.0);
}

fn bump_gradient(p: vec3<f32>) -> vec3<f32> {
    let e = 0.05;
    let h = bump_height(p);
    return vec3<f32>(
        bump_height(p + vec3<f32>(e, 0.0, 0.0)) - h,
        bump_height(p + vec3<f32>(0.0, e, 0.0)) - h,
        bump_height(p + vec3<f32>(0.0, 0.0, e)) - h,
    ) / e;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    // Object-anchored position in world units: the pattern moves with the
    // object, and keeps the same grain size whatever the object's scale.
    let m = get_world_from_local(in.instance_index);
    let basis = mat3x3<f32>(normalize(m[0].xyz), normalize(m[1].xyz), normalize(m[2].xyz));
    let p = (in.world_position.xyz - m[3].xyz) * basis + vec3<f32>(axes.seed * 13.7);

    // --- Wetness: uneven patches, stronger on upward-facing surfaces ---
    let facing_up = mix(0.6, 1.0, saturate(pbr_input.N.y * 0.5 + 0.5));
    let patches = value_noise(p * 2.5 + 5.0);
    let wet = saturate(axes.wetness * 1.6 - patches * 0.6) * facing_up;

    // --- Coarseness: speckle in colour only ---
    let grain_size = mix(0.02, 0.16, axes.coarseness);
    let grain_p = p / grain_size;
    let grain = smoothstep(0.35, 0.65, value_noise(grain_p)) * 2.0 - 1.0;
    // Fade grain that is smaller than a pixel, to avoid shimmer at distance.
    let grain_fade = 1.0 - smoothstep(0.5, 1.2, length(fwidth(grain_p)));
    let tint = 1.0 + axes.grain_contrast * grain * grain_fade;
    let darken = mix(1.0, 0.2, wet * axes.porosity);
    let base = pbr_input.material.base_color;
    pbr_input.material.base_color = vec4<f32>(base.rgb * tint * darken, base.a);

    // --- Roughness: relief in the normal only ---
    let g = basis * bump_gradient(p * axes.bump_frequency);
    let n = pbr_input.N;
    let slope = g - n * dot(g, n);
    let bump_strength = axes.roughness * 0.42 * mix(1.0, 0.4, wet);
    // Cap how far the relief bends the normal: bent past about 30 degrees it can face away
    // from the light and the eye, which showed as black dashes on the rough spheres.
    let bend = slope * bump_strength;
    let bent = length(bend);
    let capped = bend * min(1.0, 0.6 / max(bent, 1e-4));
    pbr_input.N = normalize(n - capped);

    // --- Slipperiness: gloss. Bevy's perceptual_roughness is the inverse ---
    let dry_gloss = mix(0.9, 0.12, axes.slipperiness);
    pbr_input.material.perceptual_roughness = mix(dry_gloss, min(dry_gloss, 0.1), wet);

    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
