//! Spec 0130 (3b.1) R8: colours are seen as banded OKLab (`specs/0130-the-stone-thats-soft.md`,
//! Decision 0094-2).
//!
//! Written before the implementation. A colour's truth is 8-bit sRGB; what sight reports is
//! OKLab (lightness, green to red, blue to yellow), each rounded to whole steps of
//! `PerceivedColour::STEP`. Known values are Björn Ottosson's, from OKLab's definition.

use form::PerceivedColour;

/// The repository's content colours (`content/base/materials.json5`).
const CONTENT: [[u8; 3]; 2] = [[0x9e, 0x6b, 0x3d], [0xc7, 0xc7, 0xbd]];

/// How far apart two OKLab values may be: within one band, as they are rounded to bands.
fn close(seen: [f64; 3], expected: [f64; 3]) -> bool {
    seen.iter()
        .zip(expected)
        .all(|(seen, expected)| (seen - expected).abs() <= PerceivedColour::STEP)
}

/// A linear-light channel back to 8-bit sRGB, by the standard sRGB transfer function.
fn to_srgb(linear: f32) -> f64 {
    let linear = f64::from(linear).clamp(0.0, 1.0);
    let encoded = if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    encoded * 255.0
}

#[test]
fn white_and_black_are_light_and_dark_without_colour() {
    let white = PerceivedColour::from_srgb([255, 255, 255]).oklab();
    let black = PerceivedColour::from_srgb([0, 0, 0]).oklab();

    assert!(close(white, [1.0, 0.0, 0.0]), "white: {white:?}");
    assert!(close(black, [0.0, 0.0, 0.0]), "black: {black:?}");
}

#[test]
fn known_colours_convert() {
    let known = [
        ([255, 0, 0], [0.627_955, 0.224_863, 0.125_846]),
        ([0, 255, 0], [0.866_440, -0.233_888, 0.179_498]),
        ([0, 0, 255], [0.452_014, -0.032_457, -0.311_528]),
    ];
    for (srgb, oklab) in known {
        let seen = PerceivedColour::from_srgb(srgb).oklab();
        assert!(close(seen, oklab), "{srgb:?}: {seen:?}, not {oklab:?}");
    }
}

#[test]
fn colours_come_back_within_a_step() {
    let greys = (0..=255).map(|v| [v, v, v]);
    for srgb in CONTENT.into_iter().chain(greys) {
        let linear = PerceivedColour::from_srgb(srgb).linear_rgb();
        for (channel, back) in srgb.iter().zip(linear.map(to_srgb)) {
            assert!(
                (f64::from(*channel) - back).abs() <= 1.0,
                "{srgb:?} came back as {linear:?}"
            );
        }
    }
}

#[test]
fn equal_colours_are_seen_equal() {
    let [earth, stone] = CONTENT.map(PerceivedColour::from_srgb);

    assert_eq!(
        stone,
        PerceivedColour::from_srgb([0xc7, 0xc7, 0xbd]),
        "exactly equal"
    );
    assert_ne!(earth, stone, "different colours stay apart");
    assert!(earth < stone || stone < earth, "and are ordered");
}

#[test]
fn the_step_is_fine_enough_for_3b1() {
    // Decision 0094-2: 3b.1 bands finely; slice 6 coarsens with acuity and light.
    // Checked as the test compiles: `STEP` is a constant.
    const { assert!(PerceivedColour::STEP > 0.0 && PerceivedColour::STEP <= 1.0 / 256.0) };
}
