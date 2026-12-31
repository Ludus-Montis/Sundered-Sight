use super::*;
use crate::PerceivedColour;

#[test]
fn a_full_palette_takes_no_new_entry_but_still_finds_its_own() {
    // As many entries as an index can number: nothing made out, then 65,535 more.
    let mut palette = Palette {
        entries: (0..=u16::MAX).map(|_| Vec::new()).collect(),
    };
    let grey = Feature::Colour(PerceivedColour::from_srgb([128, 128, 128]));

    assert_eq!(palette.entry_for(&[grey]), Err(PaletteError::Full));
    assert_eq!(
        palette.entry_for(&[]),
        Ok(EntryIndex::NOTHING),
        "an entry it has"
    );
}

#[test]
fn the_last_index_is_still_issued() {
    let mut palette = Palette {
        entries: (0..u16::MAX).map(|_| Vec::new()).collect(),
    };
    let grey = Feature::Colour(PerceivedColour::from_srgb([128, 128, 128]));

    assert_eq!(palette.entry_for(&[grey]), Ok(EntryIndex(u16::MAX)));
}
