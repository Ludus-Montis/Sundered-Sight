//! A colour's name, from what sight made out of it in OKLab (Decision 0130-13): a grey where it
//! has little colour, else a hue, each lighter or darker at the extremes. Words only: they
//! decide nothing.
//!
//! Watched (#153, #168): the thresholds are tuned to the room's colours, and light (slice 4)
//! changes what sight makes out.

use form::PerceivedColour;

/// Below this chroma a colour is a grey.
const GREY_CHROMA: f64 = 0.03;

/// The name of `colour`: "white", "light grey", "brown", "dark blue" and so on.
pub(crate) fn colour_name(colour: PerceivedColour) -> String {
    let [lightness, a, b] = colour.oklab();
    if a.hypot(b) < GREY_CHROMA {
        return grey(lightness).to_owned();
    }
    let hue = b.atan2(a).to_degrees().rem_euclid(360.0);
    // Orange and yellow, dark, read as brown, which is never lighter or darker.
    if (45.0..120.0).contains(&hue) && lightness < 0.62 {
        return "brown".to_owned();
    }
    let name = hue_name(hue);
    if lightness >= 0.8 {
        format!("light {name}")
    } else if lightness <= 0.4 {
        format!("dark {name}")
    } else {
        name.to_owned()
    }
}

/// A grey by its `lightness`: white, light grey, grey, dark grey or black.
fn grey(lightness: f64) -> &'static str {
    if lightness >= 0.9 {
        "white"
    } else if lightness <= 0.25 {
        "black"
    } else if lightness >= 0.75 {
        "light grey"
    } else if lightness <= 0.45 {
        "dark grey"
    } else {
        "grey"
    }
}

/// A hue by its OKLab angle in degrees, 0 to 360.
fn hue_name(hue: f64) -> &'static str {
    match hue {
        hue if hue < 15.0 => "pink",
        hue if hue < 45.0 => "red",
        hue if hue < 75.0 => "orange",
        hue if hue < 120.0 => "yellow",
        hue if hue < 180.0 => "green",
        hue if hue < 230.0 => "cyan",
        hue if hue < 290.0 => "blue",
        hue if hue < 340.0 => "purple",
        _ => "pink",
    }
}
