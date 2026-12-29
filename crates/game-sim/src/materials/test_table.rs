//! The materials the crate's unit tests fill with: soil and rock, from one table.

use super::{
    Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Texture,
};

/// Soil that looks like earth, and rock that looks like grey stone.
pub(crate) fn table() -> Materials {
    let texture = |roughness, coarseness, slipperiness| Texture {
        roughness: Fraction::new(roughness).expect("test fraction lies from 0 to 1"),
        coarseness: Fraction::new(coarseness).expect("test fraction lies from 0 to 1"),
        slipperiness: Fraction::new(slipperiness).expect("test fraction lies from 0 to 1"),
    };
    let appearance = |red, green, blue| Appearance {
        colour: SrgbColour { red, green, blue },
        hardness: Hardness::from_scale(6.0).expect("test hardness is on the scale"),
        texture: texture(0.6, 0.35, 0.15),
    };
    let entry = |scale, appearance: &str| MaterialEntry {
        hardness: Hardness::from_scale(scale).expect("test hardness is on the scale"),
        texture: texture(0.6, 0.35, 0.15),
        appearance: appearance.to_owned(),
    };
    Materials::new(
        vec![
            ("earth".to_owned(), appearance(0x9e, 0x6b, 0x3d)),
            ("grey-stone".to_owned(), appearance(0xc7, 0xc7, 0xbd)),
        ],
        vec![
            ("soil".to_owned(), entry(0.5, "earth")),
            ("rock".to_owned(), entry(6.0, "grey-stone")),
        ],
    )
    .expect("the test materials are valid")
}

/// Soil's id: the same in every table built from the same content.
pub(crate) fn soil() -> MaterialId {
    table()
        .material_named("soil")
        .expect("the test table has soil")
}

/// Rock's id.
pub(crate) fn rock() -> MaterialId {
    table()
        .material_named("rock")
        .expect("the test table has rock")
}
