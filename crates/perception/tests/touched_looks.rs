//! Spec 0130, 3b.3b R24 as Decisions 0130-9 and 0130-10 revise it: a touch tells the whole look
//! (`specs/0130-the-stone-thats-soft.md`, "After the owner's second play of 3b.3c").
//!
//! Written before the implementation. A patch taken to be a kind makes it what its look was
//! felt as, everywhere the look is seen; the look's guess stays what sight takes it to be.
//! Sight sees the wall (`fixtures`); touch feels chalk or rock on its face. Here chalk and rock
//! share grey stone's look, as two materials of one appearance would.

mod fixtures;

use fixtures::{
    Made, after, background, brown, described, felt_chalk, felt_rock, found, grey, grey_wall,
    guessed, known_by, look_reading, name, of_eight, on_face, patches, seen, soft_and_smooth,
    touched, wall,
};
use form::{Feature, Property};
use observation::SenseKind::Sight;
use view::Reading;

/// A kind's name, `None` for an unnamed kind; the outer `None` where there is no kind.
type Named<'a> = Option<Option<&'a str>>;

/// What a reading is guessed as by its first sense, and what a later one found it to be.
fn guessed_and_felt(reading: &Reading) -> (Named<'_>, Named<'_>) {
    (named(guessed(reading)), named(found(reading)))
}

/// `kind`'s name, as [`Named`] gives it.
fn named(kind: Option<&view::KnownKind>) -> Named<'_> {
    kind.map(|kind| kind.name.as_deref())
}

/// The names of what else `reading` could be, `None` for an unnamed kind.
fn others(reading: &Reading) -> Vec<Option<&str>> {
    reading
        .others
        .iter()
        .map(|kind| kind.name.as_deref())
        .collect()
}

/// Whether each patch held stood out, in the order felt.
fn stood_out(perception: &perception::Perception) -> Vec<bool> {
    patches(perception)
        .into_iter()
        .map(|(_, _, stood_out)| stood_out)
        .collect()
}

#[test]
fn a_touch_tells_the_whole_look() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 2.0), felt_chalk(), 2),
        ],
    );

    let reading = look_reading(&perception, &grey());
    assert_eq!(
        guessed_and_felt(&reading),
        (Some(Some("stone")), Some(None)),
        "stone by sight, felt as the kind the chalk taught"
    );
    let felt = found(&reading).expect("found by touch");
    assert_eq!(described(felt), (None, soft_and_smooth().as_slice()));
    assert_eq!(reading.broader.as_ref().map(name), Some("rock"));
    assert!(reading.others.is_empty());
    assert_eq!(
        reading.features,
        known_by(&grey(), Sight),
        "made out as seen"
    );
}

#[test]
fn a_touch_that_confirms_tells_the_look() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 2.0), felt_rock(), 2),
        ],
    );

    let reading = look_reading(&perception, &grey());
    assert_eq!(
        guessed_and_felt(&reading),
        (Some(Some("stone")), Some(Some("stone")))
    );
    assert!(reading.others.is_empty());
}

#[test]
fn other_looks_are_felt_as_nothing() {
    let two_looks = wall(0, |x, _, _| if x < 2.0 { Made::Grey } else { Made::Brown });
    let perception = after(
        background(),
        &[
            seen(&two_looks, 1),
            touched(on_face(1.0, 2.0), felt_chalk(), 2),
        ],
    );

    let earth = look_reading(&perception, &brown());
    assert_eq!(guessed_and_felt(&earth), (Some(Some("earth")), None));
    assert!(earth.others.is_empty());
}

/// Rock as felt at acuity 8, finer than the fixtures' 4: hard, rough, fine-ish and grippy.
fn rock_felt_finely() -> Vec<Feature> {
    vec![
        Feature::Banded(Property::Hardness, of_eight(5, 6)),
        Feature::Banded(Property::Roughness, of_eight(5, 6)),
        Feature::Banded(Property::Coarseness, of_eight(3, 4)),
        Feature::Banded(Property::Slipperiness, of_eight(1, 2)),
    ]
}

// Decision 0169-2: a sense's finding stands until that sense makes it out under better
// conditions; today, at a finer acuity.

#[test]
fn a_finding_stands_until_bettered() {
    let alike = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 2.0), felt_chalk(), 2),
            touched(on_face(3.0, 2.0), felt_rock(), 3),
        ],
    );
    let reading = look_reading(&alike, &grey());
    assert_eq!(
        guessed_and_felt(&reading),
        (Some(Some("stone")), Some(None)),
        "the rock, felt as finely as the chalk, doesn't replace it"
    );

    let finer = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 2.0), felt_chalk(), 2),
            touched(on_face(3.0, 2.0), rock_felt_finely(), 3),
        ],
    );
    let reading = look_reading(&finer, &grey());
    assert_eq!(
        guessed_and_felt(&reading),
        (Some(Some("stone")), Some(Some("stone"))),
        "felt more finely, the rock replaces it"
    );
    assert_eq!(
        others(&reading),
        [None],
        "the kind the chalk taught, still a candidate"
    );
}

#[test]
fn each_sense_expects_its_own_finding() {
    // Touch found the grey look soft. A contact made out by sight expects what sight took the
    // look to be, stone, so rock surprises nothing, though touch would have expected soft.
    let mut by_sight = touched(on_face(3.5, 3.5), felt_rock(), 3);
    by_sight.sense = observation::SenseKind::Sight;
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 1.0), felt_chalk(), 2),
            by_sight,
        ],
    );

    assert_eq!(stood_out(&perception), [true, false]);
}

#[test]
fn a_look_expects_what_it_was_felt_as() {
    let again = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 1.0), felt_chalk(), 2),
            touched(on_face(3.5, 3.5), felt_chalk(), 3),
        ],
    );
    assert_eq!(
        stood_out(&again),
        [true, false],
        "felt soft, it is expected soft"
    );

    let then_rock = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 1.0), felt_chalk(), 2),
            touched(on_face(3.5, 3.5), felt_rock(), 3),
        ],
    );
    assert_eq!(
        stood_out(&then_rock),
        [true, true],
        "hard where it was expected soft"
    );
}

#[test]
fn a_guess_changes_only_when_a_patch_is_felt() {
    let mut perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 2.0), felt_chalk(), 2),
        ],
    );
    let before = perception.beliefs().collect::<Vec<_>>();

    // Seen again, and felt again where it was felt: no new patch, so nothing new is told.
    perception.believe(&seen(&grey_wall(0), 3));
    perception.believe(&touched(on_face(2.0, 2.0), felt_chalk(), 4));
    perception.believe(&touched(on_face(2.25, 2.0), felt_chalk(), 5));

    assert_eq!(perception.beliefs().collect::<Vec<_>>(), before);
}
