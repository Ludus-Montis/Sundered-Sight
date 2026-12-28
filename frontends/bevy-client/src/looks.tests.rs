use super::*;

#[test]
fn a_looks_vertex_colour_is_its_srgb_colour_as_linear_light() {
    // Bevy reads vertex colours as linear: sRGB 0.42 is linear 0.147, not 0.42.
    let near = |found: [f32; 4], expected: [f32; 4]| {
        found
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 1e-3)
    };
    assert!(near(
        vertex_colour(Look::Earthy),
        [0.3424, 0.1473, 0.0470, 1.0]
    ));
    assert!(near(
        vertex_colour(Look::Stony),
        [0.5705, 0.5705, 0.5071, 1.0]
    ));
}
