use super::{
    Contacts, Intent, Motion, Physique, Terrain, Trial, body_contact, jumping::Jump,
    mantle::Mantle, world_footing,
};
use anatomy::{Body, Poser};

use crate::{
    motion::{Acceleration, Velocity},
    spatial::{Direction, WorldDistance, WorldPosition},
};

/// One creature as the world keeps it.
pub(super) struct Creature {
    pub(super) motion: Motion,
    /// Its body, and what it moves by, from it (spec 0184, 4.2).
    pub(super) body: Body,
    pub(super) physique: Physique,
    /// Its intended pose over time (Decision 0184-11).
    pub(super) poser: Poser,
    /// The velocity its legs alone would have given it, never pushed, and how they changed it
    /// on the last step: what the pose leans from (point 10).
    pub(super) striding: Velocity,
    pub(super) striven: Acceleration,
    pub(super) intent: Intent,
    /// What its body met on the last step, or when it was spawned.
    pub(super) contacts: Contacts,
    /// What its jump is doing.
    pub(super) jump: Jump,
    /// How its jump and walking are being tried (THROWAWAY, spec 0184, 4.1 point 3).
    pub(super) trial: Trial,
    /// The climb onto a ledge it caught, while it lasts (THROWAWAY until 4.4, point 11).
    pub(super) mantle: Option<Mantle>,
    /// Where it was told to look, horizontal, if ever: it faces that way rather than its move
    /// (spec 0184, 4.1 point 9).
    pub(super) look: Option<Direction>,
    /// Whether it was told to run rather than walk (spec 0184, 4.1 point 14).
    pub(super) running: bool,
}

impl Creature {
    /// A creature of `body`, moving by `physique`, tried as `trial`, fresh at `at` in
    /// `terrain`: at rest, facing north (+y), meaning no move, standing if `at` is on a surface
    /// and otherwise about to fall. `None` if its body would overlap solid there.
    pub(super) fn fresh(
        terrain: &Terrain,
        at: WorldPosition,
        (body, physique): (Body, Physique),
        trial: Trial,
    ) -> Option<Self> {
        if !world_footing::fits_free(terrain, at, physique.capsule.extent(WorldDistance::ZERO)) {
            return None;
        }
        Some(Self {
            motion: Motion {
                position: at,
                velocity: Velocity::ZERO,
                on_ground: world_footing::on_surface(terrain, at),
                facing: Direction::from_components(0.0, 1.0, 0.0).ok()?,
                mantling: false,
            },
            poser: Poser::new(&body),
            body,
            physique,
            striding: Velocity::ZERO,
            striven: Acceleration::ZERO,
            intent: Intent::Stop,
            contacts: Contacts {
                underfoot: body_contact::underfoot(terrain, at),
                pressed: None,
            },
            jump: Jump::default(),
            trial,
            mantle: None,
            look: None,
            running: false,
        })
    }
}
