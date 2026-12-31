// A surface's pattern, the terrain's today (spec 0130, 3b.3c; Decision 0130-5 point 10), from the owner's
// surface-axes spike (#147). Each face is drawn as it looks (Decision 0130-10): the mesh's UV
// channel carries its look's index (pattern.rs), and its look's four values are read from the
// storage buffer of every look's values by that index (Decision 0169-7). Each writes its own
// PBR input, so all show at once:
//   coarseness   -> base colour (speckle size)
//   roughness    -> normal      (relief strength)
//   hardness     -> normal      (relief shape: slumped when soft, creased when hard)
//   slipperiness -> perceptual_roughness (gloss, inverted)
// Colour stays what sight reports (Decision 0130-1 point 1). Wetness waits for weather
// (Decision 0130-4 point 4).

// The imports and the binding group are written as the spike's, which ran (#147).
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
};

// Field order must match PatternTuning in surface_pattern.rs, which documents each field;
// a test there checks it.
struct PatternTuning {
    bump_frequency: f32,
    grain_contrast: f32,
    fine_grain: f32,
    coarse_grain: f32,
    speckle_low: f32,
    speckle_high: f32,
    relief_strength: f32,
    matte: f32,
    glossy: f32,
    fade_from: f32,
    fade_to: f32,
}

// The relief's second octave: how strong it is beside the first, how much finer, and how far
// its noise is offset so the two don't line up. Part of how the relief is built, not tuning.
const OCTAVE_GAIN: f32 = 0.4;
const OCTAVE_SCALE: f32 = 2.1;
const OCTAVE_OFFSET: f32 = 17.0;

// One look's values, in the order pattern.rs's `slot` places them, 16 bytes as `Values` is; a
// test there checks the names.
struct LookValues {
    roughness: f32,
    coarseness: f32,
    slipperiness: f32,
    hardness: f32,
}

// The middle of a scale: what a face without a UV channel is drawn at (pattern.rs's UNKNOWN).
const UNKNOWN: f32 = 0.5;

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> tuning: PatternTuning;

// Every look's values, by index; the first is a look of nothing shown, so it is never empty.
@group(constants::MATERIAL_BIND_GROUP) @binding(101)
var<storage, read> looks: array<LookValues>;

// A lattice corner's value, from 0 to 1. Integer arithmetic (the pcg3d hash), so two
// neighbouring cells always give the corner they share the same value (the spike's fix for
// dark dashes and creases).
fn hash31(corner: vec3<i32>) -> f32 {
    var v = bitcast<vec3<u32>>(corner) * 1664525u + 1013904223u;
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v ^= v >> vec3<u32>(16u);
    v.x += v.y * v.z;
    return f32(v.x) / 4294967295.0;
}

// Value noise at p, and its exact gradient: the slope from the formula, not by differences.
struct Noise {
    value: f32,
    gradient: vec3<f32>,
}

fn noise(p: vec3<f32>) -> Noise {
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
    var out: Noise;
    out.value = a + k1 * u.x + k2 * u.y + k3 * u.z + k4 * u.x * u.y + k5 * u.y * u.z
        + k6 * u.z * u.x + k7 * u.x * u.y * u.z;
    out.gradient = du * vec3<f32>(
        k1 + k4 * u.y + k6 * u.z + k7 * u.y * u.z,
        k2 + k5 * u.z + k4 * u.x + k7 * u.z * u.x,
        k3 + k6 * u.x + k5 * u.y + k7 * u.x * u.y,
    );
    return out;
}

// The slope of one octave of relief, shaped by hardness (0 soft to 1 hard). Soft: the noise
// with its peaks flattened, h = n (2 - n), slumped. Hard: ridged, h = 1 - |2n - 1|, folded
// about its middle into sharp creases. Between, a blend of the two slopes.
fn relief(p: vec3<f32>, hardness: f32) -> vec3<f32> {
    let n = noise(p);
    let soft = (2.0 - 2.0 * n.value) * n.gradient;
    let hard = -2.0 * sign(2.0 * n.value - 1.0) * n.gradient;
    return mix(soft, hard, hardness);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    // A mesh without a UV channel gets a pipeline variant without that input; it draws at
    // the middle of each scale rather than failing to compile (pattern.rs's UNKNOWN). WESL's
    // conditional, @if, keeps or drops each block by Bevy's shader definitions.
    var roughness = UNKNOWN;
    var coarseness = UNKNOWN;
    var slipperiness = UNKNOWN;
    var hardness_drawn = UNKNOWN;
    @if(VERTEX_UVS_A) {
        // The index is whole on every vertex of a face, so rounding only undoes interpolation's
        // drift; one past the end, which a frame's late upload could give, reads the last.
        let at = min(u32(in.uv.x + 0.5), arrayLength(&looks) - 1u);
        let look = looks[at];
        roughness = look.roughness;
        coarseness = look.coarseness;
        slipperiness = look.slipperiness;
        hardness_drawn = look.hardness;
    }
    // Creases finer than a pixel shimmer, so the hard profile fades to the soft one there.
    let bump_p = in.world_position.xyz * tuning.bump_frequency;
    let crease_fade = 1.0 - smoothstep(tuning.fade_from, tuning.fade_to, length(fwidth(bump_p)));
    let hardness = hardness_drawn * crease_fade;

    // World space: the terrain's meshes are where the world is, so the pattern runs on
    // across region edges.
    let p = in.world_position.xyz;

    // Coarseness: speckle in colour only, faded where finer than a pixel.
    let grain_p = p / mix(tuning.fine_grain, tuning.coarse_grain, coarseness);
    let grain = smoothstep(tuning.speckle_low, tuning.speckle_high, noise(grain_p).value) * 2.0 - 1.0;
    let grain_fade = 1.0 - smoothstep(tuning.fade_from, tuning.fade_to, length(fwidth(grain_p)));
    let base = pbr_input.material.base_color;
    let tint = 1.0 + tuning.grain_contrast * grain * grain_fade;
    pbr_input.material.base_color = vec4<f32>(base.rgb * tint, base.a);

    // Roughness and hardness: relief in the normal only, two octaves.
    let second = relief(bump_p * OCTAVE_SCALE + OCTAVE_OFFSET, hardness);
    let g = relief(bump_p, hardness) + OCTAVE_GAIN * OCTAVE_SCALE * second;
    let n = pbr_input.N;
    let slope = g - n * dot(g, n);
    pbr_input.N = normalize(n - slope * roughness * tuning.relief_strength);

    // Slipperiness: gloss; Bevy's perceptual_roughness is its inverse.
    pbr_input.material.perceptual_roughness = mix(tuning.matte, tuning.glossy, slipperiness);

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
