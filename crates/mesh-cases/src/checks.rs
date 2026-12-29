use std::collections::BTreeMap;

use form::PerceivedColour;
use quantities::spatial::{WorldDistance, WorldPosition};

use crate::{case::Case, shapes::Point, triangle::Triangle};

/// A corner welded to the nearest 10 µm, so corners that two regions place alike are one.
type Key = [i64; 3];

/// Welds per metre: a corner is rounded to the nearest 1 / `WELDS_PER_METRE` m, 10 µm.
const WELDS_PER_METRE: f64 = 1e5;

/// How far to either side of a face its colour is checked: well within one sample.
const PROBE_METRES: f64 = 0.05;

/// How far from each corner toward the face's centre its colour is also probed, as a share
/// of the way: near the corner, but inside the face.
const CORNER_PROBE_SHARE: f64 = 0.1;

/// How many edges belong to exactly one triangle: none for a closed surface. Corners are
/// welded by position, so a seam between two regions' meshes closes when they agree.
/// Degenerate triangles (two corners welded together) are skipped.
///
/// Cost: O(t log t) in the triangles, for the ordered map of edges; test and benchmark
/// support only.
pub fn open_edges(triangles: &[Triangle]) -> usize {
    let mut edges: BTreeMap<[Key; 2], usize> = BTreeMap::new();
    for [a, b, c] in triangles.iter().filter_map(welded) {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            *edges.entry(sorted_pair(u, v)).or_insert(0) += 1;
        }
    }
    edges.values().filter(|&&uses| uses == 1).count()
}

/// How many triangles repeat one already drawn, whatever the order of their corners: none
/// when no seam is drawn twice.
///
/// Cost: O(t log t) in the triangles, for the ordered set; test and benchmark support only.
pub fn doubled_triangles(triangles: &[Triangle]) -> usize {
    let mut seen: BTreeMap<[Key; 3], usize> = BTreeMap::new();
    for mut corners in triangles.iter().filter_map(welded) {
        corners.sort_unstable();
        *seen.entry(corners).or_insert(0) += 1;
    }
    seen.values().map(|&count| count - 1).sum()
}

/// The farthest any triangle's centre lies from `case`'s true surface, or `None` for no
/// triangles: how closely the mesh follows the shape.
pub fn farthest_from_surface(case: Case, triangles: &[Triangle]) -> Option<WorldDistance> {
    let farthest = triangles
        .iter()
        .map(|t| case.truth(centre(t)).0.abs())
        .reduce(f64::max)?;
    WorldDistance::from_metres(farthest).ok()
}

/// How many triangles are drawn in the colour of none of the solid just behind their face. It
/// is probed a little to each side behind the face's centre and behind each corner, pulled a
/// tenth of the way in, wherever exactly one side is solid. So a face across a junction of two
/// colours, which sampling can't place more finely than a spacing, may take either.
pub fn wrong_colours(case: Case, triangles: &[Triangle]) -> usize {
    triangles
        .iter()
        .filter(|t| {
            let Some(normal) = unit_normal(t) else {
                return false;
            };
            let behind = |point: Point| {
                let at = |side: f64| case.truth(add(point, scale(normal, side * PROBE_METRES)));
                match (at(1.0), at(-1.0)) {
                    (front, back) if front.0 <= 0.0 && back.0 > 0.0 => Some(front.1),
                    (front, back) if back.0 <= 0.0 && front.0 > 0.0 => Some(back.1),
                    _ => None,
                }
            };
            let middle = centre(t);
            let probes = t.corners.map(|corner| {
                let corner = metres(corner);
                add(corner, scale(sub(middle, corner), CORNER_PROBE_SHARE))
            });
            let colours: Vec<Option<PerceivedColour>> = std::iter::once(middle)
                .chain(probes)
                .filter_map(behind)
                .map(|colour| colour.map(PerceivedColour::from_srgb))
                .collect();
            !colours.is_empty() && !colours.contains(&Some(t.colour))
        })
        .count()
}

/// How near the nearest corner of any triangle comes to `point`, or `None` for no
/// triangles: whether a mesher put a vertex at a sharp corner.
pub fn nearest_corner(triangles: &[Triangle], point: WorldPosition) -> Option<WorldDistance> {
    let target = metres(point);
    let nearest = triangles
        .iter()
        .flat_map(|t| t.corners)
        .map(|corner| length(sub(metres(corner), target)))
        .reduce(f64::min)?;
    WorldDistance::from_metres(nearest).ok()
}

fn welded(t: &Triangle) -> Option<[Key; 3]> {
    let [a, b, c] = t.corners.map(key);
    (a != b && b != c && a != c).then_some([a, b, c])
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "benchmark coordinates are metres within a few hundred of the origin"
)]
fn key(p: WorldPosition) -> Key {
    metres(p).map(|v| (v * WELDS_PER_METRE).round() as i64)
}

fn sorted_pair(u: Key, v: Key) -> [Key; 2] {
    if u <= v { [u, v] } else { [v, u] }
}

fn metres(p: WorldPosition) -> Point {
    [p.x.metres(), p.y.metres(), p.z.metres()]
}

fn centre(t: &Triangle) -> Point {
    let [a, b, c] = t.corners.map(metres);
    scale(add(add(a, b), c), 1.0 / 3.0)
}

fn unit_normal(triangle: &Triangle) -> Option<Point> {
    let [a, b, c] = triangle.corners.map(metres);
    let normal = cross(sub(b, a), sub(c, a));
    let size = length(normal);
    (size > 1e-12).then(|| scale(normal, 1.0 / size))
}

fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: Point, by: f64) -> Point {
    a.map(|v| v * by)
}

fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(a: Point) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
