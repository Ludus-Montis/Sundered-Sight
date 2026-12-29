use super::*;
use crate::materials::{Fraction, Hardness, SrgbColour, Substance};
use std::num::NonZeroU16;

/// `count` appearances, all grey, labelled in order.
fn appearances(count: u32) -> Vec<(String, Appearance)> {
    let grey = Appearance {
        colour: SrgbColour {
            red: 128,
            green: 128,
            blue: 128,
        },
        substance: Substance {
            hardness: Hardness::from_scale(5.0).expect("on the scale"),
            roughness: Fraction::new(0.5).expect("a fraction"),
            coarseness: Fraction::new(0.5).expect("a fraction"),
            slipperiness: Fraction::new(0.5).expect("a fraction"),
        },
    };
    (0..count)
        .map(|n| (format!("appearance {n:05}"), grey))
        .collect()
}

#[test]
fn more_entries_than_ids_are_refused() {
    let one_too_many = u32::from(u16::MAX) + 1;

    assert_eq!(
        Materials::new(appearances(one_too_many), Vec::new()),
        Err(MaterialsError::TooMany)
    );
}

#[test]
fn the_last_id_is_still_issued() {
    let as_many_as_fit = u32::from(u16::MAX);

    let table =
        Materials::new(appearances(as_many_as_fit), Vec::new()).expect("65,535 entries fit");
    assert_eq!(
        table.appearance_named("appearance 65534"),
        Some(AppearanceId(NonZeroU16::MAX))
    );
}
