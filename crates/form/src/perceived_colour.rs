/// A colour as sight makes it out (Decision 0094-2): OKLab, whose lightness and two colour
/// axes (green to red, blue to yellow) are each banded into whole steps of [`STEP`]. Banded,
/// so perceived colours compare and order exactly, and lookalikes share a palette entry.
/// Both conversions, from sRGB and to linear light, live here, so the senses and the client
/// can't drift apart.
///
/// [`STEP`]: PerceivedColour::STEP
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PerceivedColour {
    /// Lightness, green to red, blue to yellow: each a whole number of steps.
    bands: [i32; 3],
}

impl PerceivedColour {
    /// How finely each axis is banded in 3b.1: 1/1024 of OKLab's unit, so every 8-bit colour
    /// comes back within one 8-bit step. Slice 6 coarsens it with acuity and light.
    pub const STEP: f64 = 1.0 / 1024.0;

    /// The colour sight makes out of `srgb`, an 8-bit sRGB colour as content writes it.
    pub fn from_srgb(srgb: [u8; 3]) -> PerceivedColour {
        let [l, a, b] = oklab_of(srgb.map(decode));
        PerceivedColour {
            bands: [band(l), band(a), band(b)],
        }
    }

    /// Its band's centre in OKLab: lightness (0 black to 1 white), green to red, blue to
    /// yellow.
    pub fn oklab(self) -> [f64; 3] {
        self.bands.map(|steps| f64::from(steps) * Self::STEP)
    }

    /// The colour as linear-light red, green and blue from 0 to 1, as a GPU reads a vertex
    /// colour.
    pub fn linear_rgb(self) -> [f32; 3] {
        linear_of(self.oklab()).map(|channel| {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a channel from 0 to 1 fits f32 to well within a step"
            )]
            let narrowed = channel.clamp(0.0, 1.0) as f32;
            narrowed
        })
    }
}

/// An OKLab value as a whole number of steps.
#[expect(
    clippy::cast_possible_truncation,
    reason = "OKLab values lie within ±2, a few hundred steps"
)]
fn band(value: f64) -> i32 {
    (value / PerceivedColour::STEP).round() as i32
}

/// An 8-bit sRGB channel as linear light, by the sRGB transfer function.
fn decode(channel: u8) -> f64 {
    let encoded = f64::from(channel) / 255.0;
    if encoded <= 0.040_45 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

/// Linear sRGB to OKLab, by Björn Ottosson's matrices (2020): through the cones' long,
/// medium and short responses, then their cube roots.
fn oklab_of([red, green, blue]: [f64; 3]) -> [f64; 3] {
    let long = (0.412_221_470_8 * red + 0.536_332_536_3 * green + 0.051_445_992_9 * blue).cbrt();
    let medium = (0.211_903_498_2 * red + 0.680_699_545_1 * green + 0.107_396_956_6 * blue).cbrt();
    let short = (0.088_302_461_9 * red + 0.281_718_837_6 * green + 0.629_978_700_5 * blue).cbrt();
    [
        0.210_454_255_3 * long + 0.793_617_785_0 * medium - 0.004_072_046_8 * short,
        1.977_998_495_1 * long - 2.428_592_205_0 * medium + 0.450_593_709_9 * short,
        0.025_904_037_1 * long + 0.782_771_766_2 * medium - 0.808_675_766_0 * short,
    ]
}

/// OKLab to linear sRGB, the inverse of [`oklab_of`].
fn linear_of([lightness, green_red, blue_yellow]: [f64; 3]) -> [f64; 3] {
    let cone = |to_red: f64, to_yellow: f64| {
        (lightness + to_red * green_red + to_yellow * blue_yellow).powi(3)
    };
    let long = cone(0.396_337_777_4, 0.215_803_757_3);
    let medium = cone(-0.105_561_345_8, -0.063_854_172_8);
    let short = cone(-0.089_484_177_5, -1.291_485_548_0);
    [
        4.076_741_662_1 * long - 3.307_711_591_3 * medium + 0.230_969_929_2 * short,
        -1.268_438_004_6 * long + 2.609_757_401_1 * medium - 0.341_319_396_5 * short,
        -0.004_196_086_3 * long - 0.703_418_614_7 * medium + 1.707_614_701_0 * short,
    ]
}
