//! Decision 0169-4: a kind is guessed only where it matches what was made out, and a category
//! spans what lies within it (#169, fix 4; Decision 0023-2 point 1).
//!
//! Written before the implementation. A kind matches what it describes and contradicts
//! nothing; a property it doesn't describe, colour included, neither matches nor contradicts.
//! A kind with narrower kinds under it is a category: it allows what its narrower kinds span,
//! property by property, and states no range of its own. Looks of a chosen make are seen as
//! presences, which are matched as places are (Decision 0169-3).
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

mod fixtures;

use fixtures::{
    FACE, after, at, background, felt_chalk, grey, grey_wall, guessed, look_reading, name, of_four,
    on_face, patches, range, seen, seen_presence, stone, taught, touched,
};
use form::{Feature, Property};
use observation::SenseKind::{self, Sight, Touch};
use perception::{Knowledge, KnowledgeError, Perception, Range, TaughtKind};
use view::Reading;

/// A kind taught to `sense` alone, allowing `ranges`.
fn taught_to(label: &str, sense: SenseKind, ranges: Vec<(Property, Range)>) -> TaughtKind {
    let mut kind = taught(label, None, Vec::new());
    kind.by_sense = ranges
        .into_iter()
        .map(|(property, range)| (sense, property, range))
        .collect();
    kind
}

/// Rock, a category stating no range, over `members`, each a kind of it.
fn rock_over(members: Vec<TaughtKind>) -> Knowledge {
    let mut kinds = vec![taught("rock", None, Vec::new())];
    kinds.extend(members);
    Knowledge::new(kinds).expect("knowable")
}

/// Flint, a kind of rock: as hard as stone, and smooth.
fn flint() -> TaughtKind {
    taught(
        "flint",
        Some("rock"),
        vec![
            (Property::Hardness, range(0.5, 1.0)),
            (Property::Roughness, range(0.0, 0.25)),
        ],
    )
}

/// Grey stone's look, but with `property` made out as bands `from` to `to` of four.
fn grey_but(property: Property, from: u16, to: u16) -> Vec<Feature> {
    grey()
        .into_iter()
        .map(|feature| match feature {
            Feature::Banded(held, _) if held == property => {
                Feature::Banded(property, of_four(from, to))
            }
            other => other,
        })
        .collect()
}

/// The reading `features` get, seen on a presence by a perception knowing `knowledge`.
fn seen_as(knowledge: Knowledge, features: &[Feature]) -> Reading {
    let perception = after(
        knowledge,
        &[seen_presence(1, at(0.0, 0.0, 0.0), features.to_vec(), 1)],
    );
    look_reading(&perception, features)
}

/// The reading of the last patch `perception` holds.
fn last_patch(perception: &Perception) -> Reading {
    let held = patches(perception);
    let (_, reading, _) = held.last().expect("a patch");
    reading.clone()
}

/// Somewhere far from the wall, where no look was seen.
fn far_off() -> observation::Observation {
    touched(at(30.0, FACE, 1.0), somewhat_soft(), 9)
}

/// Felt as chalk is, but harder: between chalk and stone.
fn somewhat_soft() -> Vec<Feature> {
    felt_chalk()
        .into_iter()
        .map(|feature| match feature {
            Feature::Banded(Property::Hardness, _) => {
                Feature::Banded(Property::Hardness, of_four(1, 2))
            }
            other => other,
        })
        .collect()
}

#[test]
fn a_kind_that_describes_nothing_made_out_is_no_guess() {
    let felt_only = taught_to(
        "felt-only",
        Touch,
        vec![(Property::Hardness, range(0.5, 1.0))],
    );
    let knowledge = Knowledge::new(vec![felt_only]).expect("knowable");
    let perception = after(knowledge, &[seen(&grey_wall(0), 1)]);

    let reading = look_reading(&perception, &grey());
    assert_eq!(reading.guess, None, "sight made out nothing it describes");
    assert!(reading.others.is_empty(), "nor is it a candidate");
}

#[test]
fn a_look_within_a_category_but_no_kind_of_it_is_the_category() {
    let somewhat_rough = grey_but(Property::Roughness, 1, 2);

    let reading = seen_as(rock_over(vec![stone(), flint()]), &somewhat_rough);
    assert_eq!(guessed(&reading).map(name), Some("rock"), "{reading:?}");
    assert_eq!(reading.guess.as_ref().map(|guess| guess.by), Some(Sight));
}

#[test]
fn a_look_beyond_what_a_category_spans_is_not_the_category() {
    let soft_looking = grey_but(Property::Hardness, 0, 1);

    let reading = seen_as(rock_over(vec![stone(), flint()]), &soft_looking);
    assert_eq!(reading.guess, None, "neither stone nor flint looks so soft");
    assert!(reading.others.is_empty(), "{reading:?}");
}

#[test]
fn a_category_with_nothing_learned_under_it_spans_what_it_was_taught() {
    let perception = after(background(), &[far_off()]);

    let reading = last_patch(&perception);
    assert_eq!(
        reading.guess, None,
        "rock spans only stone yet: {reading:?}"
    );
}

#[test]
fn what_is_learned_under_a_category_widens_it() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 1.0), felt_chalk(), 2),
            far_off(),
        ],
    );

    let reading = last_patch(&perception);
    let guess = reading
        .guess
        .as_ref()
        .expect("rock now spans chalk and stone");
    assert_eq!((name(&guess.kind), guess.by), ("rock", Touch));
}

#[test]
fn what_a_kind_does_not_describe_is_no_surprise() {
    let seen_only = taught_to(
        "stone",
        Sight,
        vec![
            (Property::Hardness, range(0.5, 1.0)),
            (Property::Roughness, range(0.5, 1.0)),
        ],
    );
    let knowledge = Knowledge::new(vec![seen_only]).expect("knowable");
    let perception = after(
        knowledge,
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 1.0), felt_chalk(), 2),
        ],
    );

    let held = patches(&perception);
    let (_, _, stood_out) = held.last().expect("a patch");
    assert!(!stood_out, "stone says nothing of how it feels");
    let reading = look_reading(&perception, &grey());
    assert!(
        reading.broader.is_none(),
        "nothing learned, so no kind formed over it"
    );
}

#[test]
fn a_category_states_no_range_of_its_own() {
    let ranged_rock = taught("rock", None, vec![(Property::Hardness, range(0.25, 1.0))]);

    let refused = Knowledge::new(vec![ranged_rock, stone()]);
    assert_eq!(
        refused.err(),
        Some(KnowledgeError::RangedCategory("rock".to_owned()))
    );
}
