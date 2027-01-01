//! Moving along the ground: where a body standing somewhere stands after one tick's travel,
//! what its side pressed against if it couldn't go, and whether it walked off a drop.
//!
//! The ground half of spec 0004's movement seam: `World::step` reaches it through
//! [`advance`](super::advance), so a physics-backed model can replace what's inside.

use super::{
    BodyExtent, Terrain,
    body_contact::{self, Pressing},
    world_footing,
};
use crate::spatial::{Direction, WorldDisplacement, WorldDistance, WorldPosition};

/// The least share of a move a slide keeps: below it, the heading was all but straight at the
/// wall, and the body stops (Decision 0130-4 point 5).
const LEAST_SLIDE: f64 = 1e-6;

/// What one tick's travel along the ground comes to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct GroundStride {
    /// Where it stands, or hangs at the edge it walked off, after the tick.
    pub(super) position: WorldPosition,
    /// What its side pressed against, if anything refused the move (Decision 0130-3).
    pub(super) pressed: Option<Pressing>,
    /// Whether it walked off a drop deeper than a step, into the air (spec 0184, 4.1 point 1).
    pub(super) walked_off: bool,
}

/// One tick's `travel` along the ground for a body with `extent` standing at `from`: it goes,
/// following the ground within its step height, if its body fits there. If its side would
/// overlap solid, it slides along it instead, pressed against it; where the slide is refused
/// too, or it went straight at the solid, it stays, still pressed. Where its feet find no
/// footing but its body fits, it walks off into the air; where it fits nowhere, it stays.
pub(super) fn ground_stride(
    terrain: &Terrain,
    from: WorldPosition,
    extent: BodyExtent,
    travel: WorldDisplacement,
) -> GroundStride {
    let stays = |pressed| GroundStride {
        position: from,
        pressed,
        walked_off: false,
    };
    let Some((heading, distance)) = heading_of(travel) else {
        return stays(None);
    };
    let Some(standing) = target(terrain, from, extent, (heading, distance)) else {
        return off_the_edge(terrain, from, extent, (heading, distance)).unwrap_or(stays(None));
    };
    match body_contact::pressed_against(terrain, standing, extent, heading) {
        Some(pressing) => GroundStride {
            position: slid(terrain, from, extent, (heading, distance), pressing)
                .or_else(|| brushed(terrain, (from, standing), extent, heading, pressing))
                .unwrap_or(from),
            pressed: Some(pressing),
            walked_off: false,
        },
        None => GroundStride {
            position: standing,
            pressed: None,
            walked_off: false,
        },
    }
}

/// Where a body with no footing ahead goes: off the edge at its own height, if its body fits
/// there; `None` if it doesn't, as under a low ceiling.
fn off_the_edge(
    terrain: &Terrain,
    from: WorldPosition,
    extent: BodyExtent,
    (heading, distance): (Direction, WorldDistance),
) -> Option<GroundStride> {
    let ahead = from
        .displaced_by(WorldDisplacement::along(heading, distance))
        .ok()?;
    world_footing::fits_free(terrain, ahead, extent).then_some(GroundStride {
        position: ahead,
        pressed: None,
        walked_off: true,
    })
}

/// Where the body stands after sliding along what `pressing` met: its heading with the part
/// into the solid taken out, at the share of its travel that part leaves. `None` if nothing is
/// left of it, or the body can't stand clear there either.
fn slid(
    terrain: &Terrain,
    from: WorldPosition,
    extent: BodyExtent,
    (heading, distance): (Direction, WorldDistance),
    pressing: Pressing,
) -> Option<WorldPosition> {
    let (along, share) = along_wall(heading, pressing.into?)?;
    let travel = WorldDistance::from_metres(distance.metres() * share).ok()?;
    let standing = target(terrain, from, extent, (along, travel))?;
    body_contact::pressed_against(terrain, standing, extent, along)
        .is_none()
        .then_some(standing)
}

/// Steps a body tries, at most, to brush clear of a wall it would step into.
const BRUSHING_STEPS: u32 = 8;

/// Where the body stands if it brushes clear of what `pressing` met at `standing`, as when a
/// lip its rim reached over as a step is a wall beside it one step down (found in play,
/// 2027-01-01): the nearest of a few steps away from it, up to its radius, with footing and its
/// side clear, if that still goes on from `from` along the wall. `None` if none does, as when
/// it walked straight at the wall, so a body against a wall never trembles.
///
/// Cost: up to `BRUSHING_STEPS` footing and side probes, only when the move and the slide were
/// refused; no allocation.
fn brushed(
    terrain: &Terrain,
    (from, standing): (WorldPosition, WorldPosition),
    extent: BodyExtent,
    heading: Direction,
    pressing: Pressing,
) -> Option<WorldPosition> {
    let into = pressing.into?;
    let (along, _) = along_wall(heading, into)?;
    let step = extent.radius.metres() / f64::from(BRUSHING_STEPS);
    (1..=BRUSHING_STEPS).find_map(|k| {
        let by = step * f64::from(k);
        let away = WorldDisplacement::from_metres(-into.x() * by, -into.y() * by, 0.0).ok()?;
        let clear = world_footing::fit_at(terrain, standing.displaced_by(away).ok()?, extent)?;
        let on = from.displacement_to(clear);
        let goes_on = on.x_metres() * along.x() + on.y_metres() * along.y() > 0.0;
        let free = body_contact::pressed_against(terrain, clear, extent, along).is_none();
        (goes_on && free).then_some(clear)
    })
}

/// The way and length of the horizontal part of `travel`; `None` if it has none.
fn heading_of(travel: WorldDisplacement) -> Option<(Direction, WorldDistance)> {
    let heading = Direction::from_components(travel.x_metres(), travel.y_metres(), 0.0).ok()?;
    let distance = WorldDistance::from_metres(travel.x_metres().hypot(travel.y_metres())).ok()?;
    Some((heading, distance))
}

/// Which way, and at what share of the travel, `heading` slides along a wall lying `into`: the
/// heading with its part into the wall taken out. `None` if all but nothing is left, as when
/// it walked straight at the wall.
pub(super) fn along_wall(heading: Direction, into: Direction) -> Option<(Direction, f64)> {
    let across = (heading.x() * into.x() + heading.y() * into.y()).max(0.0);
    let (x, y) = (
        heading.x() - across * into.x(),
        heading.y() - across * into.y(),
    );
    let share = x.hypot(y);
    if share < LEAST_SLIDE {
        return None;
    }
    Some((Direction::from_components(x, y, 0.0).ok()?, share))
}

/// Where going `distance` along `heading` from `from` would stand a body with `extent`, or
/// `None` if its feet find no footing there: the step would leave the world, there is no
/// ground within a step, or no headroom above it.
fn target(
    terrain: &Terrain,
    from: WorldPosition,
    extent: BodyExtent,
    (heading, distance): (Direction, WorldDistance),
) -> Option<WorldPosition> {
    let ahead = from
        .displaced_by(WorldDisplacement::along(heading, distance))
        .ok()?;
    world_footing::fit_at(terrain, ahead, extent)
}

#[cfg(test)]
#[path = "movement.tests.rs"]
mod tests;
