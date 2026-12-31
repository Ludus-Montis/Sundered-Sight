//! Decision 0169-3 (#169, fix 3): one matcher for whatever a sense makes out, a place's look
//! or a presence's. A presence's belief carries what was made out of it, and its look is matched
//! once against what the character knows, shared with any place that looks the same.
//!
//! Written before the implementation. Sight sees a grey stone wall (`fixtures`), and a creature
//! made out as grey stone, or as earth.

mod fixtures;

use fixtures::{
    after, background, brown, grey, grey_wall, look_reading, looks, name, on_face, presences, seen,
    seen_presence,
};

#[test]
fn a_presence_carries_what_was_made_out_of_it() {
    let perception = after(
        background(),
        &[seen_presence(1, on_face(1.0, 1.0), grey(), 1)],
    );

    assert_eq!(presences(&perception), [grey()]);
}

#[test]
fn a_presence_and_a_place_that_look_alike_share_one_look() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            seen_presence(1, on_face(1.0, 1.0), grey(), 2),
        ],
    );

    let grey_looks = looks(&perception)
        .into_iter()
        .filter(|(features, _)| *features == grey())
        .count();
    assert_eq!(grey_looks, 1, "one look, matched once");
}

#[test]
fn a_presence_alone_is_matched_as_a_place_is() {
    let perception = after(
        background(),
        &[seen_presence(1, on_face(1.0, 1.0), brown(), 1)],
    );

    let reading = look_reading(&perception, &brown());
    assert_eq!(
        reading.guess.as_ref().map(|guess| name(&guess.kind)),
        Some("earth"),
        "a creature made out as earth reads as earth"
    );
}

#[test]
fn a_presence_made_out_as_nothing_has_no_look() {
    let perception = after(
        background(),
        &[seen_presence(1, on_face(1.0, 1.0), Vec::new(), 1)],
    );

    assert!(looks(&perception).is_empty());
    assert_eq!(presences(&perception), [Vec::new()]);
}
