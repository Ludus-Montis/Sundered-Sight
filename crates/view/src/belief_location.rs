use quantities::spatial::{WorldDistance, WorldPosition};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeliefLocation {
    /// Where the character believes the thing is.
    pub at: WorldPosition,
    /// How far from `at` the thing may truly be; zero while sight is exact.
    pub precision: WorldDistance,
}
