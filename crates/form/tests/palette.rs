//! Spec 0130 (3b.1) R9: a palette lists what a sense made out, once each
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0110-1).
//!
//! Written before the implementation. A region's samples each name an entry of its palette;
//! entry 0, `EntryIndex::NOTHING`, is always "nothing made out", and equal feature sets share
//! one entry, so lookalikes share an index by construction.

use form::{EntryIndex, Feature, Palette, PerceivedColour};

fn colour(srgb: [u8; 3]) -> Feature {
    Feature::Colour(PerceivedColour::from_srgb(srgb))
}

const GREY_STONE: [u8; 3] = [0xc7, 0xc7, 0xbd];
const EARTH: [u8; 3] = [0x9e, 0x6b, 0x3d];

#[test]
fn a_new_palette_has_only_nothing() {
    let palette = Palette::new();

    assert_eq!(palette.features(EntryIndex::NOTHING), Some(&[][..]));
}

#[test]
fn equal_features_share_one_entry() {
    let mut palette = Palette::new();
    let mut entry = |features: &[Feature]| palette.entry_for(features).expect("room left");

    let rock = entry(&[colour(GREY_STONE)]);
    let chalk = entry(&[colour(GREY_STONE)]);
    let soil = entry(&[colour(EARTH)]);

    assert_eq!(rock, chalk, "lookalikes share one entry");
    assert_ne!(rock, soil, "what looks different doesn't");
    assert_ne!(rock, EntryIndex::NOTHING);
    assert_eq!(palette.features(rock), Some(&[colour(GREY_STONE)][..]));
    assert_eq!(palette.features(soil), Some(&[colour(EARTH)][..]));
}

#[test]
fn no_features_is_nothing() {
    let mut palette = Palette::new();

    assert_eq!(palette.entry_for(&[]), Ok(EntryIndex::NOTHING));
}

#[test]
fn an_entry_another_palette_made_is_not_this_ones() {
    let mut bigger = Palette::new();
    bigger.entry_for(&[colour(EARTH)]).expect("room left");
    let stone = bigger.entry_for(&[colour(GREY_STONE)]).expect("room left");

    assert_eq!(Palette::new().features(stone), None);
}

// Spec 0130, 3b.3b: perception matches each look a palette lists.

#[test]
fn entries_list_each_once_in_order() {
    let mut palette = Palette::new();
    for features in [[colour(GREY_STONE)], [colour(EARTH)], [colour(GREY_STONE)]] {
        palette.entry_for(&features).expect("room left");
    }

    let entries = palette.entries().collect::<Vec<_>>();
    assert_eq!(
        entries,
        [&[][..], &[colour(GREY_STONE)][..], &[colour(EARTH)][..]],
        "nothing made out first, then each set once, as first given"
    );
}
