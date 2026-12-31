//! Spec 0130, 3b.3b R24: a felt patch guesses the surface joined to it, nearby
//! (`specs/0130-the-stone-thats-soft.md`, 3b.3b settled points 2 and 8).
//!
//! Written before the implementation. A stretch is the wall's surface samples with the
//! patch's look, joined to it through face neighbours with that look, within the patch's
//! region and its neighbours: no reach in metres (Decision 0130-8). One left with no samples
//! is dropped.
//! Sight sees the wall (`fixtures`); touch feels chalk or rock on its face.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

mod fixtures;

use fixtures::{
    Made, SURFACE, after, at, background, felt_chalk, felt_rock, grey, grey_wall, known_by, name,
    on_face, seen, stretches, surface, touched, wall,
};
use observation::SenseKind::{Sight, Touch};
use quantities::spatial::WorldPosition;

/// The samples of the one stretch held.
fn the_stretch(perception: &perception::Perception) -> Vec<WorldPosition> {
    let mut held = stretches(perception).into_iter();
    let (samples, _) = held.next().expect("a stretch");
    assert!(held.next().is_none(), "one stretch");
    samples
}

#[test]
fn a_patch_guesses_the_surface_joined_to_it() {
    let felt = on_face(2.0, 2.0);
    let perception = after(
        background(),
        &[seen(&grey_wall(0), 1), touched(felt, felt_chalk(), 2)],
    );

    let held = stretches(&perception);
    assert_eq!(held.len(), 1);
    let (samples, reading) = &held[0];
    let guess = reading.guess.as_ref().expect("a guess");
    assert_eq!(guess.kind.name, None, "the kind the chalk taught");
    assert_eq!((guess.by, guess.nearby), (Touch, true));
    assert_eq!(reading.broader.as_ref().map(name), Some("rock"));
    let others = reading.others.iter().map(name).collect::<Vec<_>>();
    assert_eq!(others, ["stone"], "what the look is taken for");
    assert_eq!(reading.features, known_by(&grey(), Sight));

    for sample in [surface(2.0, 2.0), surface(0.0, 0.0), surface(3.75, 3.75)] {
        assert!(samples.contains(&sample), "{sample:?} is joined and near");
    }
    assert!(
        samples.iter().all(|sample| {
            let on_surface = (sample.y.metres() - SURFACE).abs() < 1e-9;
            on_surface
        }),
        "only surface samples, however far they are joined"
    );
    assert!(
        !samples.contains(&at(2.0, 2.25, 2.0)),
        "not the solid behind"
    );
    let mut unique = samples.clone();
    unique.sort_by(|a, b| {
        [a.x.metres(), a.y.metres(), a.z.metres()]
            .partial_cmp(&[b.x.metres(), b.y.metres(), b.z.metres()])
            .expect("finite")
    });
    unique.dedup();
    assert_eq!(unique.len(), samples.len(), "each sample once");
}

#[test]
fn a_stretch_stops_only_at_a_break() {
    // Brown stone through the wall at x = 3 m, and a slot of open air through it at z = 1 m.
    let broken = wall(0, |x, _, z| {
        if (x - 3.0).abs() < 1e-9 {
            Made::Brown
        } else if (z - 1.0).abs() < 1e-9 {
            Made::Air
        } else {
            Made::Grey
        }
    });
    let perception = after(
        background(),
        &[
            seen(&broken, 1),
            touched(on_face(2.0, 2.0), felt_chalk(), 2),
        ],
    );

    let samples = the_stretch(&perception);
    assert!(samples.contains(&surface(2.75, 2.0)), "up to the brown");
    assert!(!samples.contains(&surface(3.0, 2.0)), "not the brown");
    assert!(
        !samples.contains(&surface(3.25, 2.0)),
        "nor what lies past it"
    );
    assert!(samples.contains(&surface(2.0, 1.25)), "up to the slot");
    assert!(
        !samples.contains(&surface(2.0, 0.75)),
        "nor what lies past it"
    );

    let plain = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 1.0), felt_chalk(), 2),
        ],
    );
    let samples = the_stretch(&plain);
    assert!(samples.contains(&surface(3.75, 3.75)), "3.9 m off, joined");
}

#[test]
fn a_stretch_reaches_into_the_next_region() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            seen(&grey_wall(1), 2),
            touched(on_face(3.5, 2.0), felt_chalk(), 3),
        ],
    );

    let samples = the_stretch(&perception);
    assert!(samples.contains(&surface(3.75, 2.0)));
    assert!(
        samples.contains(&surface(4.5, 2.0)),
        "across the edge at x = 4 m"
    );
    let at_four = samples
        .iter()
        .filter(|sample| **sample == surface(4.0, 2.0))
        .count();
    assert_eq!(at_four, 1, "a sample both regions carry is held once");
}

#[test]
fn the_last_patch_felt_guesses() {
    // A chalk patch and a rock patch on one look: the rock, felt last, takes the whole
    // joined surface, and the chalk's stretch, left with none, is dropped.
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(1.0, 2.0), felt_chalk(), 2),
            touched(on_face(2.5, 2.0), felt_rock(), 3),
        ],
    );

    let held = stretches(&perception);
    assert_eq!(held.len(), 1, "the chalk's stretch is dropped");
    let (samples, reading) = &held[0];
    assert!(
        samples.contains(&surface(0.25, 2.0)),
        "all of the joined surface"
    );
    let guess = reading.guess.as_ref().expect("a guess");
    assert_eq!(name(&guess.kind), "stone");
    assert_eq!((guess.by, guess.nearby), (Touch, true));
    let others = reading
        .others
        .iter()
        .map(|kind| kind.name.clone())
        .collect::<Vec<_>>();
    assert_eq!(others, [None], "the kind the chalk taught");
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

#[test]
fn an_older_stretch_learns_what_it_could_be() {
    // Brown stone through the wall at x = 2 m parts it: the rock's stretch, left of it, is
    // never taken by the chalk's, right of it, though both are grey stone's look.
    let parted = wall(0, |x, _, _| {
        if (x - 2.0).abs() < 1e-9 {
            Made::Brown
        } else {
            Made::Grey
        }
    });
    let perception = after(
        background(),
        &[
            seen(&parted, 1),
            touched(on_face(0.5, 0.5), felt_rock(), 2),
            touched(on_face(3.5, 3.5), felt_chalk(), 3),
        ],
    );

    let held = stretches(&perception);
    let (_, rock) = held.first().expect("the rock's stretch, formed first");
    assert_eq!(
        rock.guess.as_ref().map(|guess| name(&guess.kind)),
        Some("stone")
    );
    let others = rock
        .others
        .iter()
        .map(|kind| kind.name.clone())
        .collect::<Vec<_>>();
    assert_eq!(
        others,
        [None],
        "it could be the soft stuff, learned after it formed"
    );
}

#[test]
fn a_shallow_groove_does_not_break_a_stretch() {
    // Open air at x = 3 m in the face's own layer only: the solid behind still joins the sides.
    let grooved = wall(0, |x, y, _| {
        if (x - 3.0).abs() < 1e-9 && y < 2.1 {
            Made::Air
        } else {
            Made::Grey
        }
    });
    let perception = after(
        background(),
        &[
            seen(&grooved, 1),
            touched(on_face(2.5, 2.0), felt_chalk(), 2),
        ],
    );

    let samples = the_stretch(&perception);
    assert!(
        samples.contains(&surface(3.25, 2.0)),
        "across the groove, joined behind it"
    );
    assert!(
        samples.contains(&at(3.0, 2.25, 2.0)),
        "the groove's floor is surface too"
    );
}

// Spec 0130, 3b.3c R28: a patch and its stretch are taken to be as felt.

#[test]
fn a_patch_and_its_stretch_are_taken_to_be_as_felt() {
    let perception = after(
        background(),
        &[
            seen(&grey_wall(0), 1),
            touched(on_face(2.0, 2.0), felt_chalk(), 2),
        ],
    );

    let held = fixtures::patches(&perception);
    let (_, patch, _) = held.first().expect("a patch");
    assert_eq!(patch.substance, felt_chalk());
    let (_, stretch) = stretches(&perception)
        .into_iter()
        .next()
        .expect("a stretch");
    assert_eq!(
        stretch.substance,
        felt_chalk(),
        "what was felt at its patch"
    );
}
