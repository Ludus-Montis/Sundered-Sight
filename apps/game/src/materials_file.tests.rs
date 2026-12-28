use super::*;

#[test]
fn a_colour_is_read_from_hex_digits() {
    assert_eq!(
        colour("#9e6B3d"),
        Some(SrgbColour {
            red: 0x9e,
            green: 0x6b,
            blue: 0x3d,
        })
    );
}

#[test]
fn anything_else_is_not_a_colour() {
    for text in [
        "9e6b3d", "#9e6b3", "#9e6b3d0", "#+e6b3d", "#9e6b3g", "#ééé", "",
    ] {
        assert_eq!(colour(text), None, "{text:?}");
    }
}
