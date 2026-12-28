use super::*;
use crate::materials::SrgbColour;

#[test]
fn more_entries_than_ids_are_refused() {
    let grey = Appearance {
        colour: SrgbColour {
            red: 128,
            green: 128,
            blue: 128,
        },
    };
    let appearances = (0..=u32::from(u16::MAX) + 1)
        .map(|n| (format!("appearance {n:05}"), grey))
        .collect();

    assert_eq!(
        Materials::new(appearances, Vec::new()),
        Err(MaterialsError::TooMany)
    );
}

#[test]
fn the_last_id_is_still_issued() {
    let grey = Appearance {
        colour: SrgbColour {
            red: 128,
            green: 128,
            blue: 128,
        },
    };
    let appearances = (0..=u32::from(u16::MAX))
        .map(|n| (format!("appearance {n:05}"), grey))
        .collect();

    let table = Materials::new(appearances, Vec::new()).expect("65,536 entries fit");
    assert_eq!(
        table.appearance_named("appearance 65535"),
        Some(AppearanceId(u16::MAX))
    );
}
