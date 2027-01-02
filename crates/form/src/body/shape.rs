use quantities::spatial::WorldDistance;

/// A simple solid: what a part's core or a surface element is shaped as (Decision 0184-12).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// A cone with rounded ends, running from its part's joint along the part: `length` from
    /// the joint to the far end, rounded ends within it.
    RoundCone {
        /// From the joint to the far end.
        length: WorldDistance,
        /// Its radius at the joint.
        start_radius: WorldDistance,
        /// Its radius at the far end.
        end_radius: WorldDistance,
    },
    /// A box with rounded edges, running from its part's joint along the part: its near face at
    /// the joint.
    RoundBox {
        /// Half its size along each of its part's axes.
        half_extents: [WorldDistance; 3],
        /// How round its edges are.
        rounding: WorldDistance,
    },
    /// An ellipsoid: a surface element's shape.
    Ellipsoid {
        /// Its radius along each of its own axes.
        radii: [WorldDistance; 3],
    },
}
