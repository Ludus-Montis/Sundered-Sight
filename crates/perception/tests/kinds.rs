//! Spec 0130, 3b.3b R20 to R23: looks matched against the kinds a character knows, surprise
//! against what a look leads it to expect, a surprise teaching a kind, and each patch's
//! reading (`specs/0130-the-stone-thats-soft.md`, Decision 0130-5).
//!
//! Written before the implementation. Sight sees a wall of grey stone; touch feels it as rock
//! or as chalk (`fixtures`). The character knows rock, stone (a kind of rock) and earth. A
//! reading's features are in property order (colour, hardness, roughness, coarseness,
//! slipperiness), and within a property by sense, sight before touch.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

mod fixtures;

use fixtures::{
    Made, after, background, brown, described, earth, felt_chalk, felt_rock, grey, grey_wall,
    known_by, look_reading, looks, name, of_eight, of_four, on_face, patches, range, seen,
    soft_and_smooth, stone, taught, touched, wall,
};
use form::{Feature, Property};
use observation::SenseKind::{Sight, Touch};
use perception::Knowledge;
use view::{KnownFeature, Reading};

/// What grey stone's look leads the character to expect: stone, by sight, under rock.
fn assert_reads_stone_by_sight(reading: &Reading) {
    let guess = reading.guess.as_ref().expect("a guess");
    assert_eq!(name(&guess.kind), "stone");
    assert_eq!((guess.by, guess.elsewhere), (Sight, false));
    assert_eq!(reading.broader.as_ref().map(name), Some("rock"));
}

// R20: a look is matched once.

#[test]
fn each_look_is_matched_once() {
    let two_looks = wall(0, |x, _, _| if x < 2.0 { Made::Grey } else { Made::Brown });
    let perception = after(
        background(),
        &[
            seen(&two_looks, 1),
            seen(&grey_wall(1), 2),
            seen(&two_looks, 3),
        ],
    );

    let held = looks(&perception);
    let features = held
        .iter()
        .map(|(features, _)| features.clone())
        .collect::<Vec<_>>();
    assert_eq!(features.len(), 2, "grey and brown, once each: {features:?}");
    assert!(features.contains(&grey()) && features.contains(&brown()));
}

#[test]
fn a_look_reads_as_the_kind_it_fits() {
    let perception = after(background(), &[seen(&grey_wall(0), 1)]);

    let reading = look_reading(&perception, &grey());
    assert_reads_stone_by_sight(&reading);
    assert!(reading.others.is_empty(), "nothing else known looks so");
    assert_eq!(reading.features, known_by(&grey(), Sight));

    let earth = look_reading(
        &after(background(), &[seen(&wall(0, |_, _, _| Made::Brown), 1)]),
        &brown(),
    );
    assert_eq!(
        earth.guess.map(|guess| name(&guess.kind).to_owned()),
        Some("earth".to_owned())
    );
    assert_eq!(earth.broader, None, "earth is a kind of nothing known");
}

#[test]
fn a_look_that_fits_nothing_has_no_guess() {
    let knowledge = Knowledge::new(vec![earth()]).expect("knowable");
    let perception = after(knowledge, &[seen(&grey_wall(0), 1)]);

    let reading = look_reading(&perception, &grey());
    assert_eq!(reading.guess, None);
    assert_eq!(reading.broader, None);
    assert!(reading.others.is_empty());
    assert_eq!(reading.features, known_by(&grey(), Sight));
}

#[test]
fn a_look_that_fits_two_kinds_has_no_guess() {
    let slate = taught("slate", None, vec![(Property::Hardness, range(0.5, 1.0))]);
    let stone_alone = taught("stone", None, stone().ranges);
    let knowledge = Knowledge::new(vec![stone_alone, slate]).expect("knowable");
    let perception = after(knowledge, &[seen(&grey_wall(0), 1)]);

    let reading = look_reading(&perception, &grey());
    assert_eq!(reading.guess, None, "two candidates, neither broader");
    let others = reading.others.iter().map(name).collect::<Vec<_>>();
    assert_eq!(others, ["stone", "slate"], "in the order known");
    assert_eq!(reading.broader, None, "they share no broader kind");
}

// R21: surprise.

#[test]
fn what_feels_as_expected_does_not_stand_out() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 1.0), felt_rock(), 2),
        ],
    );

    let held = patches(&perception);
    assert_eq!(held.len(), 1);
    let (_, _, stood_out) = &held[0];
    assert!(!stood_out, "the first patch, but felt as stone feels");
}

#[test]
fn what_feels_unexpected_stands_out() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 1.0), felt_rock(), 2),
            touched(on_face(3.0, 1.0), felt_chalk(), 3),
        ],
    );

    let stood_out = patches(&perception)
        .into_iter()
        .map(|(_, _, stood_out)| stood_out)
        .collect::<Vec<_>>();
    assert_eq!(stood_out, [false, true], "the chalk is softer than stone");
}

#[test]
fn without_a_guess_patches_stand_out_as_before() {
    // No kind fits grey stone, so 3b.2's rule holds: the first stands out, and so does one
    // that feels different from the nearest.
    let knowledge = Knowledge::new(vec![earth()]).expect("knowable");
    let perception = after(
        knowledge,
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 1.0), felt_rock(), 2),
            touched(on_face(2.0, 1.0), felt_rock(), 3),
            touched(on_face(3.0, 1.0), felt_chalk(), 4),
        ],
    );

    let stood_out = patches(&perception)
        .into_iter()
        .map(|(_, _, stood_out)| stood_out)
        .collect::<Vec<_>>();
    assert_eq!(stood_out, [true, false, true]);
}

// R22: a surprise teaches a kind.

#[test]
fn a_surprise_teaches_an_unnamed_kind() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 1.0), felt_chalk(), 2),
        ],
    );

    // The look is taken to be what was felt (Decision 0130-9), and could be what it was taken
    // for before.
    let reading = look_reading(&perception, &grey());
    let guess = reading.guess.as_ref().expect("a guess");
    assert_eq!(described(&guess.kind), (None, soft_and_smooth().as_slice()));
    assert_eq!((guess.by, guess.elsewhere), (Touch, true));
    assert_eq!(reading.broader.as_ref().map(name), Some("rock"));
    let others = reading.others.iter().map(name).collect::<Vec<_>>();
    assert_eq!(others, ["stone"]);
    assert_eq!(
        reading.features,
        known_by(&grey(), Sight),
        "what was made out of the look is unchanged"
    );
}

#[test]
fn a_surprise_without_a_broader_kind_forms_one() {
    let stone_alone = taught("stone", None, stone().ranges);
    let knowledge = Knowledge::new(vec![stone_alone]).expect("knowable");
    let perception = after(
        knowledge,
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 1.0), felt_chalk(), 2),
        ],
    );

    let reading = look_reading(&perception, &grey());
    let broader = reading
        .broader
        .as_ref()
        .expect("a broader kind formed over both");
    assert_eq!(
        described(broader),
        (None, &[][..]),
        "unnamed, and apart by nothing"
    );
    assert_eq!(
        reading.guess.map(|guess| guess.kind.name),
        Some(None),
        "the kind the chalk taught (Decision 0130-9)"
    );
    let others = reading.others.iter().map(name).collect::<Vec<_>>();
    assert_eq!(others, ["stone"]);
}

#[test]
fn a_kind_already_learned_is_not_learned_again() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 1.0), felt_chalk(), 2),
            touched(on_face(3.5, 3.5), felt_chalk(), 3),
        ],
    );

    let reading = look_reading(&perception, &grey());
    assert_eq!(
        reading.others.len(),
        1,
        "one soft stuff: {:?}",
        reading.others
    );
    let stood_out = patches(&perception)
        .into_iter()
        .map(|(_, _, stood_out)| stood_out)
        .collect::<Vec<_>>();
    assert_eq!(
        stood_out,
        [true, false],
        "the first unlike stone; the second like the soft stuff the look then expects"
    );
}

// R23: a patch's reading.

#[test]
fn a_patch_reads_what_was_felt_and_seen() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 1.0), felt_chalk(), 2),
        ],
    );

    let held = patches(&perception);
    let (_, reading, _) = held.first().expect("a patch");
    let guess = reading.guess.as_ref().expect("a guess");
    assert_eq!(described(&guess.kind), (None, soft_and_smooth().as_slice()));
    assert_eq!((guess.by, guess.elsewhere), (Touch, false));
    assert_eq!(reading.broader.as_ref().map(name), Some("rock"));
    let others = reading.others.iter().map(name).collect::<Vec<_>>();
    assert_eq!(others, ["stone"]);

    // The look agrees with nothing felt: each property twice, by sight then by touch.
    let look = grey();
    let (&colour, seen_bands) = look.split_first().expect("a colour first");
    let mut expected = vec![KnownFeature {
        feature: colour,
        by: vec![Sight],
    }];
    for (&seen_feature, felt_feature) in seen_bands.iter().zip(felt_chalk()) {
        expected.push(KnownFeature {
            feature: seen_feature,
            by: vec![Sight],
        });
        expected.push(KnownFeature {
            feature: felt_feature,
            by: vec![Touch],
        });
    }
    assert_eq!(reading.features, expected);
}

#[test]
fn a_patch_felt_as_expected_is_confirmed() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 1.0), felt_rock(), 2),
        ],
    );

    let held = patches(&perception);
    let (_, reading, _) = held.first().expect("a patch");
    let guess = reading.guess.as_ref().expect("a guess");
    assert_eq!(name(&guess.kind), "stone");
    assert_eq!((guess.by, guess.elsewhere), (Touch, false));
    assert!(reading.others.is_empty());

    let mut expected = known_by(&grey()[..1], Sight);
    expected.extend(felt_rock().into_iter().map(|feature| KnownFeature {
        feature,
        by: vec![Sight, Touch],
    }));
    assert_eq!(
        reading.features, expected,
        "colour seen; the rest seen and felt alike"
    );
}

#[test]
fn agreeing_senses_keep_the_narrower_bands() {
    // Felt at acuity 8 within what sight placed at 4: they agree, and touch's finer bands are kept.
    let mut finer = felt_rock();
    finer[0] = Feature::Hardness(of_eight(5, 6));
    let perception = after(
        background(),
        &[seen(&grey_wall(0), 1), touched(on_face(2.0, 1.0), finer, 2)],
    );

    let held = patches(&perception);
    let (_, reading, _) = held.first().expect("a patch");
    assert_eq!(
        reading.features.get(1),
        Some(&KnownFeature {
            feature: Feature::Hardness(of_eight(5, 6)),
            by: vec![Sight, Touch],
        })
    );
}

// Settled point 10: what is learned reaches the patches felt before it.

#[test]
fn an_older_patch_learns_what_it_could_be() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 1.0), felt_rock(), 2),
            touched(on_face(3.5, 3.5), felt_chalk(), 3),
        ],
    );

    let held = patches(&perception);
    let (_, rock, rock_stood_out) = held.first().expect("the rock felt first");
    assert_eq!(
        rock.guess.as_ref().map(|guess| name(&guess.kind)),
        Some("stone")
    );
    let others = rock.others.iter().map(described).collect::<Vec<_>>();
    assert_eq!(
        others,
        [(None, soft_and_smooth().as_slice())],
        "it could be the soft stuff, learned after it was felt"
    );
    assert!(!rock_stood_out, "whether it stood out stays as it was");
}

#[test]
fn a_surprise_unlike_any_learned_kind_teaches_another() {
    // Soft like the chalk, but rough and coarse where the chalk was smooth and fine.
    let gritty = vec![
        Feature::Hardness(of_four(0, 1)),
        Feature::Roughness(of_four(3, 4)),
        Feature::Coarseness(of_four(3, 4)),
        Feature::Slipperiness(of_four(0, 1)),
    ];
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 1.0), felt_chalk(), 2),
            touched(on_face(3.5, 3.5), gritty, 3),
        ],
    );

    let reading = look_reading(&perception, &grey());
    assert_eq!(
        reading.others.len(),
        2,
        "the soft stuff and the gritty stuff"
    );
}

// Spec 0130, 3b.3c R28: readings say what a surface is taken to be like.

#[test]
fn a_looks_substance_is_as_it_looks() {
    let perception = after(background(), &[seen(&grey_wall(0), 1)]);

    let reading = look_reading(&perception, &grey());
    assert_eq!(
        reading.substance,
        grey()[1..],
        "its bands, without its colour"
    );
}

#[test]
fn a_look_is_taken_to_be_as_last_felt() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 1.0), felt_rock(), 2),
            touched(on_face(3.5, 3.5), felt_chalk(), 3),
        ],
    );

    assert_eq!(
        look_reading(&perception, &grey()).substance,
        felt_chalk(),
        "the look, as its last patch was felt (Decision 0130-9)"
    );
    let substances = patches(&perception)
        .into_iter()
        .map(|(_, reading, _)| reading.substance)
        .collect::<Vec<_>>();
    assert_eq!(
        substances,
        [felt_rock(), felt_chalk()],
        "each as it was felt"
    );
}
