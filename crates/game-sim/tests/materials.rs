//! Spec 0130 (3b.1) R1: materials are a table of true properties, each naming a shared
//! appearance (Decisions 0021-3, 0094-1, 0094-3). 3b.3a R10: fractions, and texture on
//! materials and appearances (Decision 0130-4).
//!
//! Written before the implementation. The table here is the repository's content in
//! miniature: soil looks like earth, and rock and chalk both look like grey stone.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use game_sim::{
    materials::{
        Appearance, Fraction, FractionError, Hardness, HardnessError, MaterialEntry, Materials,
        MaterialsError, SrgbColour, Substance,
    },
    terrain::Terrain,
    world::World,
};
use quantities::spatial::WorldDistance;

fn hardness(scale: f64) -> Hardness {
    Hardness::from_scale(scale).expect("test value is on the scale")
}

fn fraction(value: f64) -> Fraction {
    Fraction::new(value).expect("test value lies from 0 to 1")
}

fn substance(scale: f64, roughness: f64, coarseness: f64, slipperiness: f64) -> Substance {
    Substance {
        hardness: hardness(scale),
        roughness: fraction(roughness),
        coarseness: fraction(coarseness),
        slipperiness: fraction(slipperiness),
    }
}

/// An appearance of a colour that looks hard, rough, fine and grippy, as grey stone does.
fn appearance(red: u8, green: u8, blue: u8) -> Appearance {
    Appearance {
        colour: SrgbColour { red, green, blue },
        substance: substance(6.0, 0.6, 0.35, 0.15),
    }
}

fn entry(scale: f64, appearance: &str) -> MaterialEntry {
    MaterialEntry {
        substance: substance(scale, 0.4, 0.1, 0.35),
        appearance: appearance.to_owned(),
    }
}

fn appearances() -> Vec<(String, Appearance)> {
    vec![
        ("earth".to_owned(), appearance(0x9e, 0x6b, 0x3d)),
        ("grey-stone".to_owned(), appearance(0xc7, 0xc7, 0xbd)),
    ]
}

fn entries() -> Vec<(String, MaterialEntry)> {
    vec![
        ("soil".to_owned(), entry(0.5, "earth")),
        ("rock".to_owned(), entry(6.0, "grey-stone")),
        ("chalk".to_owned(), entry(1.0, "grey-stone")),
    ]
}

fn table() -> Materials {
    Materials::new(appearances(), entries()).expect("the test table is valid")
}

// R1: A hardness is on the scale from 0 to 10, both ends included.

#[test]
fn a_hardness_is_on_the_scale() {
    for scale in [0.0, 1.0, 6.5, 10.0] {
        let value = Hardness::from_scale(scale).expect("on the scale");
        assert!((value.scale() - scale).abs() < 1e-12, "{scale} kept");
    }
    assert!(hardness(1.0) < hardness(6.0), "hardnesses are ordered");
}

// Spec 0130, 3b.2: a sense bands a hardness by where it lies on its scale (Decision 0130-3).
#[test]
fn a_hardness_is_a_fraction_of_its_scale() {
    for (scale, fraction) in [(0.0, 0.0), (2.5, 0.25), (6.0, 0.6), (10.0, 1.0)] {
        let found = hardness(scale).fraction().value();
        assert!(
            (found - fraction).abs() < 1e-12,
            "{scale} lies {found} of the way along, not {fraction}"
        );
    }
}

#[test]
fn a_hardness_off_the_scale_is_refused() {
    assert_eq!(
        Hardness::from_scale(-0.1),
        Err(HardnessError::OutOfRange),
        "below 0"
    );
    assert_eq!(
        Hardness::from_scale(10.1),
        Err(HardnessError::OutOfRange),
        "above 10"
    );
    for scale in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            Hardness::from_scale(scale),
            Err(HardnessError::NotFinite),
            "{scale}"
        );
    }
}

// R10: A fraction lies from 0 to 1, both ends included.

#[test]
fn a_fraction_lies_from_nought_to_one() {
    for value in [0.0, 0.35, 0.5, 1.0] {
        let found = Fraction::new(value).expect("from 0 to 1").value();
        assert!((found - value).abs() < 1e-12, "{value} kept, not {found}");
    }
    assert!(fraction(0.1) < fraction(0.4), "fractions are ordered");
}

#[test]
fn a_value_outside_is_not_a_fraction() {
    for value in [-0.01, 1.01, 6.0] {
        assert_eq!(
            Fraction::new(value),
            Err(FractionError::OutOfRange),
            "{value}"
        );
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            Fraction::new(value),
            Err(FractionError::NotFinite),
            "{value}"
        );
    }
}

// R10: A material holds its texture; an appearance its apparent hardness and texture.

#[test]
fn materials_and_appearances_hold_their_substance() {
    let table = table();
    let chalk = table
        .material_named("chalk")
        .and_then(|id| table.material(id))
        .expect("chalk is in the table");
    assert_eq!(
        chalk.substance,
        substance(1.0, 0.4, 0.1, 0.35),
        "a material keeps its true texture"
    );
    let grey_stone = table
        .appearance(chalk.appearance)
        .expect("chalk's appearance");
    assert_eq!(
        grey_stone.substance.hardness,
        hardness(6.0),
        "its appearance looks hard though chalk is soft"
    );
    assert_eq!(
        grey_stone.substance,
        substance(6.0, 0.6, 0.35, 0.15),
        "and looks rougher and coarser than chalk is"
    );
}

// R1: Materials name their appearance by label; lookalikes share one appearance id.

#[test]
fn lookalike_materials_share_one_appearance() {
    let table = table();
    let material = |label| {
        let id = table
            .material_named(label)
            .expect("the material is in the table");
        table
            .material(id)
            .expect("an id the table issued names a material")
    };
    let grey_stone = table.appearance_named("grey-stone").expect("in the table");
    let earth = table.appearance_named("earth").expect("in the table");

    assert_eq!(material("rock").appearance, grey_stone);
    assert_eq!(material("chalk").appearance, grey_stone);
    assert_eq!(material("soil").appearance, earth);
    assert_ne!(grey_stone, earth);
    assert_eq!(
        table.appearance(grey_stone),
        Some(appearance(0xc7, 0xc7, 0xbd)),
        "the shared appearance holds its colour"
    );
    assert_eq!(
        material("chalk").substance.hardness,
        hardness(1.0),
        "each keeps its own hardness"
    );
    assert_eq!(material("rock").substance.hardness, hardness(6.0));
    assert_eq!(
        table.material_named("granite"),
        None,
        "an unknown label names nothing"
    );
}

// R1: Ids follow label order, so the same content always gives the same ids.

#[test]
fn ids_follow_label_order() {
    let mut reversed_appearances = appearances();
    reversed_appearances.reverse();
    let mut reversed_entries = entries();
    reversed_entries.reverse();
    let first = table();
    let reversed = Materials::new(reversed_appearances, reversed_entries).expect("valid");

    for label in ["soil", "rock", "chalk"] {
        assert_eq!(
            first.material_named(label),
            reversed.material_named(label),
            "{label}'s id doesn't depend on the order it was listed in"
        );
    }
    let id = |label| first.material_named(label).expect("in the table");
    assert!(
        id("chalk") < id("rock") && id("rock") < id("soil"),
        "ids follow the labels' order"
    );
}

// R1: A duplicate label, or a material naming an unknown appearance, is refused.

#[test]
fn a_duplicate_label_is_refused() {
    let mut twice = entries();
    twice.push(("rock".to_owned(), entry(7.0, "grey-stone")));
    assert_eq!(
        Materials::new(appearances(), twice).err(),
        Some(MaterialsError::DuplicateLabel("rock".to_owned())),
        "a material listed twice"
    );

    let mut twice = appearances();
    twice.push(("earth".to_owned(), appearance(0, 0, 0)));
    assert_eq!(
        Materials::new(twice, entries()).err(),
        Some(MaterialsError::DuplicateLabel("earth".to_owned())),
        "an appearance listed twice"
    );
}

#[test]
fn an_unknown_appearance_is_refused() {
    let mut unknown = entries();
    unknown.push(("glass".to_owned(), entry(5.5, "clear")));
    assert_eq!(
        Materials::new(appearances(), unknown).err(),
        Some(MaterialsError::UnknownAppearance {
            material: "glass".to_owned(),
            appearance: "clear".to_owned(),
        })
    );
}

// R1: The world reports the table it was built with.

#[test]
fn the_world_reports_its_materials() {
    let spacing = WorldDistance::from_metres(0.25).expect("a distance");
    let world = World::new(Terrain::new(spacing).expect("a valid spacing"), table());

    let materials = world.materials();
    let chalk = materials
        .material_named("chalk")
        .expect("the world's table has chalk");
    assert_eq!(
        materials
            .material(chalk)
            .map(|material| material.substance.hardness),
        Some(hardness(1.0))
    );
}

// R1: Errors say why, naming the labels at fault (for content's messages, spec 0130 R3).

#[test]
fn errors_say_why() {
    let message = |error: &dyn std::error::Error| error.to_string();
    assert!(message(&HardnessError::NotFinite).contains("finite"));
    assert!(message(&HardnessError::OutOfRange).contains("0 to 10"));
    assert!(message(&FractionError::NotFinite).contains("finite"));
    assert!(message(&FractionError::OutOfRange).contains("0 to 1"));

    let duplicate = message(&MaterialsError::DuplicateLabel("rock".to_owned()));
    assert!(duplicate.contains("rock"), "{duplicate}");
    let unknown = message(&MaterialsError::UnknownAppearance {
        material: "glass".to_owned(),
        appearance: "clear".to_owned(),
    });
    assert!(
        unknown.contains("glass") && unknown.contains("clear"),
        "{unknown}"
    );
    assert!(message(&MaterialsError::TooMany).contains("65,535"));
}
