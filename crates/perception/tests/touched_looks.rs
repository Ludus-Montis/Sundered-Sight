//! Spec 0130, 3b.3b R24 as Decision 0130-9 revises it: a touch teaches the whole look
//! (`specs/0130-the-stone-thats-soft.md`, "After the frame drops of 3b.3c").
//!
//! Written before the implementation. A patch taken to be a kind makes it its look's guess,
//! everywhere the look is seen, by touch, felt elsewhere; the look is taken to be like what was
//! felt there. Sight sees the wall (`fixtures`); touch feels chalk or rock on its face. Here
//! chalk and rock share grey stone's look, as two materials of one appearance would.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

mod fixtures;

use fixtures::{
    Made, after, background, brown, described, felt_chalk, felt_rock, grey, grey_wall, known_by,
    look_reading, name, on_face, patches, seen, soft_and_smooth, touched, wall,
};
use observation::SenseKind::{Sight, Touch};
use view::Reading;

/// The name of the kind `reading` guesses, `None` for an unnamed one; by which sense, and
/// whether by what was felt elsewhere.
fn guessed(reading: &Reading) -> (Option<&str>, observation::SenseKind, bool) {
    let guess = reading.guess.as_ref().expect("a guess");
    (guess.kind.name.as_deref(), guess.by, guess.elsewhere)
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
fn a_touch_takes_the_whole_look_as_felt() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 2.0), felt_chalk(), 2),
        ],
    );

    let reading = look_reading(&perception, &grey());
    assert_eq!(
        guessed(&reading),
        (None, Touch, true),
        "the kind the chalk taught"
    );
    let soft = &reading.guess.as_ref().expect("a guess").kind;
    assert_eq!(described(soft), (None, soft_and_smooth().as_slice()));
    assert_eq!(reading.broader.as_ref().map(name), Some("rock"));
    assert_eq!(others(&reading), [Some("stone")], "what it was taken for");
    assert_eq!(
        reading.features,
        known_by(&grey(), Sight),
        "made out as seen"
    );
    assert_eq!(reading.substance, felt_chalk(), "like what was felt");
}

#[test]
fn a_touch_that_confirms_takes_the_look_as_felt() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 2.0), felt_rock(), 2),
        ],
    );

    let reading = look_reading(&perception, &grey());
    assert_eq!(guessed(&reading), (Some("stone"), Touch, true));
    assert!(reading.others.is_empty());
    assert_eq!(reading.substance, felt_rock());
}

#[test]
fn other_looks_keep_their_guess_by_sight() {
    let two_looks = wall(0, |x, _, _| if x < 2.0 { Made::Grey } else { Made::Brown });
    let perception = after(
        background(),
        &[
            seen(&two_looks, 1),
            touched(on_face(1.0, 2.0), felt_chalk(), 2),
        ],
    );

    let earth = look_reading(&perception, &brown());
    assert_eq!(guessed(&earth), (Some("earth"), Sight, false));
    assert!(earth.others.is_empty());
    assert_eq!(earth.substance, brown()[1..], "as it looks");
}

#[test]
fn the_look_is_taken_as_last_felt() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 2.0), felt_chalk(), 2),
            touched(on_face(3.0, 2.0), felt_rock(), 3),
        ],
    );

    let reading = look_reading(&perception, &grey());
    assert_eq!(guessed(&reading), (Some("stone"), Touch, true));
    assert_eq!(others(&reading), [None], "the kind the chalk taught");
    assert_eq!(reading.substance, felt_rock());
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

    // Seen again, and felt again where it was felt: no new patch, so no new guess.
    perception.believe(&seen(&grey_wall(0), 3));
    perception.believe(&touched(on_face(2.0, 2.0), felt_chalk(), 4));
    perception.believe(&touched(on_face(2.25, 2.0), felt_chalk(), 5));

    assert_eq!(perception.beliefs().collect::<Vec<_>>(), before);
}
