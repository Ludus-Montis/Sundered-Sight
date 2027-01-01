use crate::{
    motion::Velocity,
    spatial::{Direction, WorldPosition},
};

/// How a creature's capsule moves: state 4.1 owns, for anatomy to read (Decision 0184-1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    /// Where its feet are.
    pub position: WorldPosition,
    /// How fast and which way it moves.
    pub velocity: Velocity,
    /// Whether it stands on the ground, rather than falls or flies.
    pub on_ground: bool,
    /// Which way it faces: horizontal, and turned only towards a move it intends.
    pub facing: Direction,
    /// Whether it is climbing onto a ledge it caught (spec 0184, 4.1 point 11), taking no
    /// control meanwhile.
    pub mantling: bool,
}
