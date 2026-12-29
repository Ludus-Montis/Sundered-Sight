use super::*;
use crate::materials::SrgbColour;

/// `count` appearances, all grey, labelled in order.
fn appearances(count: u32) -> Vec<(String, Appearance)> {
    let grey = Appearance {
        colour: SrgbColour {
            red: 128,
            green: 128,
            blue: 128,
        },
    };
    (0..count)
        .map(|n| (format!("appearance {n:05}"), grey))
        .collect()
}

#[test]
fn more_entries_than_ids_are_refused() {
    let one_too_many = u32::from(u16::MAX) + 2;

    assert_eq!(
        Materials::new(appearances(one_too_many), Vec::new()),
        Err(MaterialsError::TooMany)
    );
}

#[test]
fn the_last_id_is_still_issued() {
    let as_many_as_fit = u32::from(u16::MAX) + 1;

    let table =
        Materials::new(appearances(as_many_as_fit), Vec::new()).expect("65,536 entries fit");
    assert_eq!(
        table.appearance_named("appearance 65535"),
        Some(AppearanceId(u16::MAX))
    );
}
