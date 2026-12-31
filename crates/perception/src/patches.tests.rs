//! Spec 0130, 3b.3a settled point 4: only patches in the contact's region and the 26 around it
//! count, so one farther off is never compared (#146).
use std::num::NonZeroU16;

use form::{Bands, Feature, Property};
use observation::ContactPart::{Body, Underfoot};
use quantities::spatial::{WorldCoordinate, WorldPosition};

use super::*;

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("test value is a coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

/// A contact `part` made at `at`, by touch.
fn touch(part: observation::ContactPart, at: WorldPosition) -> Contact {
    Contact {
        sense: observation::SenseKind::Touch,
        part,
        at,
    }
}

/// Band `index` of 4 of hardness.
fn band(index: u16) -> Vec<Feature> {
    let four = NonZeroU16::new(4).expect("4 is not zero");
    vec![Feature::Banded(
        Property::Hardness,
        Bands::new(index, index + 1, four).expect("test band is within 4"),
    )]
}

#[test]
fn a_patch_beyond_the_neighbouring_regions_is_not_compared() {
    // Regions are 4 m a side: a patch at x = 1 m lies two regions from one at x = 9 m.
    let mut patches = Patches::default();
    patches.hold(touch(Body, at(1.0, 1.0, 1.0)), band(2));

    assert_eq!(
        patches.judge(touch(Body, at(9.0, 1.0, 1.0)), &band(2)),
        Some(true),
        "felt the same as a patch 8 m off, but nothing near: it stands out, as a first does"
    );
}

#[test]
fn a_part_with_nothing_near_is_compared_with_any_part_near() {
    // The body's last patch is far off; the floor underfoot is near and made out the same.
    let mut patches = Patches::default();
    patches.hold(touch(Body, at(1.0, 1.0, 1.0)), band(0));
    patches.hold(touch(Underfoot, at(9.0, 1.0, 0.0)), band(2));

    assert_eq!(
        patches.judge(touch(Body, at(9.0, 1.5, 1.0)), &band(2)),
        Some(false),
        "compared with the floor near it, not the body's far patch"
    );
}

#[test]
fn the_neighbouring_regions_are_twenty_seven() {
    let around = nearby(RegionIndex { x: 0, y: 0, z: 0 }).collect::<Vec<_>>();

    assert_eq!(around.len(), 27);
    assert!(
        around.windows(2).all(|pair| pair[0] < pair[1]),
        "in order, each once"
    );
    assert!(around.iter().all(|region| {
        [region.x, region.y, region.z]
            .iter()
            .all(|axis| (-1..=1).contains(axis))
    }));
}

#[test]
fn a_patch_never_reaches_past_the_next_region() {
    // Every point within a patch's reach of another lies in its region or the next, so the
    // 27 regions searched hold every patch that could match: here along x across 12 m.
    let reach = PATCH.metres();
    for step in 0..1200_u32 {
        let x = f64::from(step) * 0.01 - 4.0;
        let (here, there) = (
            RegionIndex::containing(at(x, 0.0, 0.0)),
            RegionIndex::containing(at(x + reach, 0.0, 0.0)),
        );
        assert!(
            there.x - here.x <= 1,
            "{reach} m from x = {x} m lies two regions on"
        );
    }
}
