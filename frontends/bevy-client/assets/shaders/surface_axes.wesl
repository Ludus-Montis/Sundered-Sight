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

// Field order must match SurfaceAxes in surface_axes.rs. 9 x f32.
struct SurfaceAxes {
    roughness: f32,
    coarseness: f32,
    slipperiness: f32,
    wetness: f32,
    porosity: f32,
    grain_contrast: f32,
    bump_frequency: f32,
    seed: f32,
    // Diagnostic: 1 shows the bent normal as colour instead of lighting it.
    show_normals: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> axes: SurfaceAxes;

// A lattice corner's value, from 0 to 1. Integer arithmetic (the pcg3d hash), so two
// neighbouring cells always give the corner they share the same value: a float hash let the
// compiler round (i + 1) * k differently from i' * k, and fract() turned that into a jump.
fn hash31(corner: vec3<i32>) -> f32 {
    var v = bitcast<vec3<u32>>(corner) * 1664525u + 1013904223u;
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v ^= v >> vec3<u32>(16u);
    v.x += v.y * v.z;
    return f32(v.x) / 4294967295.0;
}

fn value_noise(p: vec3<f32>) -> f32 {
    let i = vec3<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let x00 = mix(hash31(i), hash31(i + vec3<i32>(1, 0, 0)), u.x);
    let x10 = mix(hash31(i + vec3<i32>(0, 1, 0)), hash31(i + vec3<i32>(1, 1, 0)), u.x);
    let x01 = mix(hash31(i + vec3<i32>(0, 0, 1)), hash31(i + vec3<i32>(1, 0, 1)), u.x);
    let x11 = mix(hash31(i + vec3<i32>(0, 1, 1)), hash31(i + vec3<i32>(1, 1, 1)), u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

// Value noise and its exact gradient: the same field as value_noise, with the slope taken
// from its formula rather than by finite differences, so it is smooth everywhere.
fn noise_gradient(p: vec3<f32>) -> vec3<f32> {
    let i = vec3<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let du = 6.0 * f * (1.0 - f);
    let a = hash31(i);
    let b = hash31(i + vec3<i32>(1, 0, 0));
    let c = hash31(i + vec3<i32>(0, 1, 0));
    let d = hash31(i + vec3<i32>(1, 1, 0));
    let e = hash31(i + vec3<i32>(0, 0, 1));
    let f1 = hash31(i + vec3<i32>(1, 0, 1));
    let g = hash31(i + vec3<i32>(0, 1, 1));
    let h = hash31(i + vec3<i32>(1, 1, 1));
    let k1 = b - a;
    let k2 = c - a;
    let k3 = e - a;
    let k4 = a - b - c + d;
    let k5 = a - c - e + g;
    let k6 = a - b - e + f1;
    let k7 = -a + b + c - d + e - f1 - g + h;
    return du * vec3<f32>(
        k1 + k4 * u.y + k6 * u.z + k7 * u.y * u.z,
        k2 + k5 * u.z + k4 * u.x + k7 * u.z * u.x,
        k3 + k6 * u.x + k5 * u.y + k7 * u.x * u.y,
    );
}

// The slope of the relief: two octaves of value noise.
fn bump_gradient(p: vec3<f32>) -> vec3<f32> {
    return noise_gradient(p) + 0.4 * 2.1 * noise_gradient(p * 2.1 + 17.0);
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
    pbr_input.N = normalize(n - slope * bump_strength);

    // --- Slipperiness: gloss. Bevy's perceptual_roughness is the inverse ---
    let dry_gloss = mix(0.9, 0.12, axes.slipperiness);
    pbr_input.material.perceptual_roughness = mix(dry_gloss, min(dry_gloss, 0.1), wet);

    if axes.show_normals > 0.5 {
        var shown: FragmentOutput;
        shown.color = vec4<f32>(pbr_input.N * 0.5 + 0.5, 1.0);
        return shown;
    }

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
