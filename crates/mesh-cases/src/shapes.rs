/// A point in metres, x, y and z: only inside this crate, where the cases are built.
pub(crate) type Point = [f64; 3];

/// A colour as 8-bit sRGB, as content writes it.
pub(crate) type Srgb = [u8; 3];

/// One fill of a case: a shape, solid inside, and its sRGB colour; or a carve, open inside.
pub(crate) enum Fill {
    /// A box from `min` to `max`.
    Box {
        min: Point,
        max: Point,
        colour: Srgb,
    },
    /// A box whose top slopes up along x from its low corner to its high one.
    Ramp {
        min: Point,
        max: Point,
        colour: Srgb,
    },
    /// A box whose top is rolling hills between `min.z` and `max.z`.
    Hills {
        min: Point,
        max: Point,
        colour: Srgb,
    },
    /// A gyroid, a surface through nearly every cell, inside a box: the worst case.
    Gyroid {
        min: Point,
        max: Point,
        colour: Srgb,
    },
    /// A box of open air cut out of what came before.
    Carve { min: Point, max: Point },
}

/// The gyroid's period: a full wave every 2 m, so a surface every metre or so.
const GYROID_PERIOD: f64 = 2.0;

impl Fill {
    /// The signed distance from `p` to this fill's surface: negative inside. Exact for a box,
    /// close enough near the surface for the others.
    fn distance(&self, p: Point) -> f64 {
        match *self {
            Fill::Box { min, max, .. } | Fill::Carve { min, max } => box_distance(p, min, max),
            Fill::Ramp { min, max, .. } => {
                let rise = (max[2] - min[2]) / (max[0] - min[0]);
                let plane = (p[2] - min[2] - (p[0] - min[0]) * rise) / rise.hypot(1.0);
                box_distance(p, min, max).max(plane)
            }
            Fill::Hills { min, max, .. } => box_distance(p, min, max).max(above_hills(p, min, max)),
            Fill::Gyroid { min, max, .. } => box_distance(p, min, max).max(gyroid(p)),
        }
    }
}

/// The signed distance from `p` to the box from `min` to `max`.
pub(crate) fn box_distance(p: Point, min: Point, max: Point) -> f64 {
    let mut outside = 0.0;
    let mut inside = f64::NEG_INFINITY;
    for ((v, low), high) in p.into_iter().zip(min).zip(max) {
        let q = (low - v).max(v - high);
        outside += q.max(0.0).powi(2);
        inside = inside.max(q);
    }
    outside.sqrt() + inside.min(0.0)
}

/// How far `p` is above rolling hills whose tops lie between `min.z` and `max.z`: the height
/// difference, scaled by the slope so it is near the true distance.
fn above_hills(p: Point, min: Point, max: Point) -> f64 {
    let [x, y, z] = p;
    let middle = min[2] + (max[2] - min[2]) * 0.7;
    let amplitude = (max[2] - min[2]) * 0.2;
    let height = middle + amplitude * (0.9 * x).sin() * (0.7 * y).cos();
    let dx = amplitude * 0.9 * (0.9 * x).cos() * (0.7 * y).cos();
    let dy = -amplitude * 0.7 * (0.9 * x).sin() * (0.7 * y).sin();
    (z - height) / (1.0 + dx * dx + dy * dy).sqrt()
}

/// The gyroid's value at `p`, scaled to about a distance near its surface.
fn gyroid(point: Point) -> f64 {
    let wave = std::f64::consts::TAU / GYROID_PERIOD;
    let [x, y, z] = point.map(|v| v * wave);
    let value = x.sin() * y.cos() + y.sin() * z.cos() + z.sin() * x.cos();
    value / (wave * 1.5)
}

/// What the fills make at `p`, as the world fills its terrain: each fill within `clamp` of
/// `p` brings the surface nearer, a solid point takes the colour of the last fill that holds
/// it, a carve opens what it covers, and open air is clamped at `clamp`. Pass infinity for
/// the true distance.
pub(crate) fn sample(fills: &[Fill], p: Point, clamp: f64) -> (f64, Option<Srgb>) {
    let mut distance = clamp;
    let mut colour = None;
    for fill in fills {
        let e = fill.distance(p);
        match *fill {
            Fill::Carve { .. } => {
                distance = distance.max(-e);
                if distance > 0.0 {
                    colour = None;
                }
            }
            Fill::Box { colour: c, .. }
            | Fill::Ramp { colour: c, .. }
            | Fill::Hills { colour: c, .. }
            | Fill::Gyroid { colour: c, .. } => {
                if e > clamp {
                    continue;
                }
                distance = distance.min(e);
                if e <= 0.0 {
                    colour = Some(c);
                }
            }
        }
    }
    (distance.min(clamp), colour)
}

#[cfg(test)]
#[path = "shapes.tests.rs"]
mod tests;
