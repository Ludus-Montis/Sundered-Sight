//! #169 fix 5, for patches: a patch is held by the sense that made it out, and a contact is
//! judged only against patches its own sense made (#177).
//!
//! Written before the implementation. Echolocation stands for any second sense that makes out
//! a surface at a point; no sense reports it yet. Within a sense, patches are judged as
//! before (`touch.rs`): a contact is a patch already held if the same part met one within
//! 0.5 m made out the same, and a new patch stands out if it differs from the nearest the same
//! part met, or, while that part has met nothing, from the nearest of any part. A sense's very
//! first patch stands out.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

mod fixtures;

use fixtures::{after, at, of_four, patches};
use form::{Feature, Property};
use observation::{
    ContactPart::{self, Body, Underfoot},
    Noticed, Observation, ObserverId, PerceivedPosition,
    SenseKind::{self, Echolocation, Touch},
};
use perception::Knowledge;
use quantities::{
    spatial::{WorldDistance, WorldPosition},
    time::{SimDuration, SimTime},
};

fn soft() -> Vec<Feature> {
    vec![Feature::Banded(Property::Hardness, of_four(0, 1))]
}

fn hard() -> Vec<Feature> {
    vec![Feature::Banded(Property::Hardness, of_four(2, 3))]
}

/// `sense`'s report, on `tick`, of a surface `part` met at `place`, made out as `features`.
fn made(
    sense: SenseKind,
    part: ContactPart,
    place: WorldPosition,
    features: Vec<Feature>,
    tick: u64,
) -> Observation {
    Observation {
        observer: ObserverId::new(0),
        sense,
        when: SimTime::START + SimDuration::from_ticks(tick),
        noticed: Noticed::Contact {
            part,
            position: PerceivedPosition::At {
                at: place,
                precision: WorldDistance::ZERO,
            },
            features,
        },
    }
}

/// Where each patch is and whether it stood out, in the order formed, after `observations`.
fn stood_out(observations: &[Observation]) -> Vec<(WorldPosition, bool)> {
    patches(&after(Knowledge::default(), observations))
        .into_iter()
        .map(|(place, _, stood_out)| (place, stood_out))
        .collect()
}

#[test]
fn what_one_sense_made_out_is_not_another_senses_patch() {
    let here = at(0.0, 0.0, 0.0);

    let held = stood_out(&[
        made(Touch, Body, here, hard(), 1),
        made(Echolocation, Body, here, hard(), 2),
    ]);
    assert_eq!(
        held,
        [(here, true), (here, true)],
        "echolocation holds its own patch, its first, though touch felt the same there"
    );
}

#[test]
fn a_senses_first_patch_is_not_judged_against_another_senses() {
    let (felt, echoed) = (at(0.0, 0.0, 0.0), at(1.0, 0.0, 0.0));

    let held = stood_out(&[
        made(Touch, Underfoot, felt, soft(), 1),
        made(Echolocation, Body, echoed, soft(), 2),
    ]);
    assert_eq!(
        held,
        [(felt, true), (echoed, true)],
        "made out as touch felt nearby, but echolocation's first: it stands out"
    );
}

#[test]
fn within_a_sense_patches_are_judged_as_before() {
    let (here, near) = (at(0.0, 0.0, 0.0), at(1.0, 0.0, 0.0));

    let held = stood_out(&[
        made(Echolocation, Body, here, soft(), 1),
        made(Echolocation, Body, here, soft(), 2),
        made(Echolocation, Body, near, soft(), 3),
        made(Echolocation, Underfoot, near, hard(), 4),
    ]);
    assert_eq!(
        held,
        [(here, true), (near, false), (near, true)],
        "the same patch again is nothing new; the same farther off doesn't stand out; \
         another part's first is judged against the nearest of any part"
    );
}
