/// A point of a drawn surface: world axes (x east, y north, z up), in metres, as `f32` for a
/// frontend's vertex buffers. Absolute, not region-relative, so a region's mesh needs no
/// transform; `f32` keeps it to about half a millimetre within 4 km of the origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfacePoint {
    metres: [f32; 3],
}

impl SurfacePoint {
    /// Its x, y and z, in metres.
    pub fn metres(self) -> [f32; 3] {
        self.metres
    }

    /// The point nearest `metres` that `f32` holds.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "f32 is what a frontend draws; rounding to it is the point"
    )]
    pub(crate) fn from_metres(metres: [f64; 3]) -> Self {
        Self {
            metres: metres.map(|v| v as f32),
        }
    }
}

/// Which way a face of a drawn surface points, out of the solid: a unit vector in world
/// axes, as `f32`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceNormal {
    components: [f32; 3],
}

impl SurfaceNormal {
    /// Its x, y and z: of unit length together.
    pub fn components(self) -> [f32; 3] {
        self.components
    }

    /// The normal along `unit`, which the caller has made unit length.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "f32 is what a frontend draws; rounding to it is the point"
    )]
    pub(crate) fn from_unit(unit: [f64; 3]) -> Self {
        Self {
            components: unit.map(|v| v as f32),
        }
    }
}
