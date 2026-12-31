//! Spec 0130, 3b.3c R30: each face is drawn by what it is taken to be, and a change says which
//! regions' faces it touches (`specs/0130-the-stone-thats-soft.md`, settled points 1 to 3).
//!
//! Written before the implementation. A face is drawn by the substance of the reading at its
//! centre, in the ping's order: the patch that reaches it, else its look (Decision 0130-9: no
//! stretches). Its four values are the middles of the substance's
//! bands: `uv_0` roughness and coarseness, `uv_1` slipperiness and hardness, four vertices a
//! quad. The floor here is region (0, 0, 0), solid below z = 0.875 m, all grey stone's look.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::{collections::BTreeSet, num::NonZeroU16, sync::Arc};

use api::Update;
use bevy_client::{Known, Looks, Pattern, Touched, pattern};
use form::{
    Bands, Feature, Palette, PerceivedColour, PlaceForm, RegionIndex, SampledVolume, VolumeSample,
};
use quantities::spatial::{SurfaceDistance, WorldCoordinate, WorldDistance, WorldPosition};
use view::{Belief, BeliefContent, BeliefId, BeliefLocation, Reading};

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let c = |m| WorldCoordinate::from_metres(m).expect("a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

fn of_four(from: u16, to: u16) -> Bands {
    Bands::new(from, to, NonZeroU16::new(4).expect("not zero")).expect("within 4")
}

/// Grey stone's look: its colour, hard, rough, fine, grippy.
fn grey() -> Vec<Feature> {
    vec![
        Feature::Colour(PerceivedColour::from_srgb([0xc7, 0xc7, 0xbd])),
        Feature::Hardness(of_four(2, 3)),
        Feature::Roughness(of_four(2, 3)),
        Feature::Coarseness(of_four(1, 2)),
        Feature::Slipperiness(of_four(0, 1)),
    ]
}

/// Chalk as felt: soft, smooth, fine, a little slicker.
fn chalk() -> Vec<Feature> {
    vec![
        Feature::Hardness(of_four(0, 1)),
        Feature::Roughness(of_four(1, 2)),
        Feature::Coarseness(of_four(0, 1)),
        Feature::Slipperiness(of_four(1, 2)),
    ]
}

/// A floor of region (`x`, 0, 0), solid below z = 0.875 m, made out as grey stone.
fn floor(x: i64) -> SampledVolume {
    let mut palette = Palette::new();
    let seen = palette.entry_for(&grey()).expect("room in the palette");
    let distance = |m| SurfaceDistance::from_metres(m).expect("finite");
    let mut samples = Vec::new();
    for _ in 0..20 {
        for _ in 0..20 {
            for k in 0..20_u32 {
                let z = -0.5 + 0.25 * f64::from(k);
                samples.push(VolumeSample {
                    distance: distance(z - 0.875),
                    seen,
                });
            }
        }
    }
    let region = RegionIndex { x, y: 0, z: 0 };
    SampledVolume::new(region, samples, palette).expect("every sample")
}

fn reading(substance: Vec<Feature>) -> Reading {
    Reading {
        broader: None,
        guess: None,
        others: Vec::new(),
        features: Vec::new(),
        substance,
    }
}

fn look(id: u64) -> Belief {
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Look {
            features: grey(),
            reading: reading(grey()[1..].to_vec()),
        },
    }
}

fn patch(id: u64, place: WorldPosition) -> Belief {
    Belief {
        id: BeliefId::new(id),
        content: BeliefContent::Patch {
            location: BeliefLocation::At {
                at: place,
                precision: WorldDistance::from_metres(0.5).expect("a distance"),
            },
            reading: reading(chalk()),
            stood_out: true,
        },
    }
}

/// The values a quad is drawn with: roughness, coarseness, slipperiness, hardness.
fn drawn(pattern: &Pattern, quad: usize) -> [f32; 4] {
    let vertex = quad * 4;
    let ([roughness, coarseness], [slipperiness, hardness]) =
        (pattern.uv_0[vertex], pattern.uv_1[vertex]);
    for corner in vertex..vertex + 4 {
        assert_eq!(
            pattern.uv_0[corner], pattern.uv_0[vertex],
            "one value a quad"
        );
        assert_eq!(
            pattern.uv_1[corner], pattern.uv_1[vertex],
            "one value a quad"
        );
    }
    [roughness, coarseness, slipperiness, hardness]
}

/// The quad whose centre is nearest `point`.
fn quad_nearest(looks: &Looks, point: WorldPosition) -> usize {
    (0..)
        .map_while(|quad| looks.centre(quad).map(|centre| (quad, centre)))
        .min_by(|(_, a), (_, b)| {
            a.distance_to(point)
                .metres()
                .total_cmp(&b.distance_to(point).metres())
        })
        .map(|(quad, _)| quad)
        .expect("a quad")
}

#[test]
fn each_face_is_drawn_by_what_it_is_taken_to_be() {
    let volume = floor(0);
    let looks = Looks::of(&volume);
    let mut known = Known::default();
    for update in [
        Update::Add(look(1)),
        Update::Add(patch(2, at(1.0, 1.0, 0.875))),
    ] {
        known.apply(&update);
    }

    let pattern = pattern(&looks, &known);
    let quad = |x, y| drawn(&pattern, quad_nearest(&looks, at(x, y, 0.875)));
    assert_eq!(
        quad(1.0, 1.0),
        [0.375, 0.125, 0.375, 0.125],
        "the patch: chalk as felt"
    );
    assert_eq!(
        quad(0.5, 3.5),
        [0.625, 0.375, 0.125, 0.625],
        "its look: grey stone"
    );
    let vertices = pattern.uv_0.len();
    assert_eq!(vertices, pattern.uv_1.len());
    assert_eq!(vertices % 4, 0, "four vertices a quad");
}

#[test]
fn with_nothing_held_a_face_is_drawn_as_its_look() {
    let volume = floor(0);
    let looks = Looks::of(&volume);

    let pattern = pattern(&looks, &Known::default());
    let quad = quad_nearest(&looks, at(2.0, 2.0, 0.875));
    assert_eq!(drawn(&pattern, quad), [0.625, 0.375, 0.125, 0.625]);
}

fn regions(indices: &[i64]) -> Touched {
    Touched::Regions(
        indices
            .iter()
            .map(|&x| RegionIndex { x, y: 0, z: 0 })
            .collect::<BTreeSet<_>>(),
    )
}

#[test]
fn a_change_says_what_it_touches() {
    let mut known = Known::default();

    assert_eq!(
        known.apply(&Update::Add(patch(1, at(3.9, 1.0, 0.875)))),
        regions(&[0, 1]),
        "a patch: its region and those within its reach"
    );
    assert_eq!(
        known.apply(&Update::Remove(BeliefId::new(1))),
        regions(&[0, 1])
    );
    assert_eq!(
        known.apply(&Update::Add(look(3))),
        Touched::Look(grey()),
        "a look: every region holding it"
    );
    let place = Belief {
        id: BeliefId::new(4),
        content: BeliefContent::Place(PlaceForm::Region(Arc::new(floor(0)))),
    };
    assert_eq!(known.apply(&Update::Add(place)), Touched::Nothing);
    assert_eq!(
        known.apply(&Update::Remove(BeliefId::new(9))),
        Touched::Nothing
    );
}

#[test]
fn a_look_touches_faces_only_when_its_substance_changes() {
    let mut known = Known::default();
    assert_eq!(
        known.apply(&Update::Add(look(1))),
        Touched::Look(grey()),
        "a look new"
    );

    let mut reread = look(1);
    if let BeliefContent::Look { reading, .. } = &mut reread.content {
        reading.features = Vec::new();
    }
    assert_eq!(
        known.apply(&Update::Change(reread)),
        Touched::Nothing,
        "read again, as when a kind is learned, but taken to be the same"
    );

    let mut swapped = look(1);
    if let BeliefContent::Look { reading, .. } = &mut swapped.content {
        reading.substance = chalk();
    }
    assert_eq!(
        known.apply(&Update::Change(swapped)),
        Touched::Look(grey()),
        "taken to be something else now"
    );
    assert_eq!(
        known.apply(&Update::Remove(BeliefId::new(1))),
        Touched::Look(grey())
    );
}
