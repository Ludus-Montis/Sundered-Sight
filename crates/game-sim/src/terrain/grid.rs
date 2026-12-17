use super::Material;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct GridIndex {
    x: i64,
    y: i64,
    z: i64,
}

pub(super) struct Sample {
    _density: f32,
    _material: Option<Material>,
}

// struct Point {
//     x: f64,
//     y: f64,
//     z: f64,
// }

// pub fn index_below(metres, spacing) -> i64 {
//     (metres / spacing).floor() as i64
// }

// pub fn box_signed_distance(point: Point, region: WorldBounds) -> f64 {
//     // Implementation for signed distance calculation
//     unimplemented!()
// }

// pub fn lerp(a, b, t) -> f64 {
//     a + (b - a) * t
// }
