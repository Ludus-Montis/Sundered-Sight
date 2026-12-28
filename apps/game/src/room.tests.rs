//! Spec 0003 R3, through the room's terrain: a floor, walls and steps, in soil and rock,
//! stored where sight can see it (spec 0006, 3a.4).
use super::*;
use game_sim::terrain::Surface;

fn top_at(terrain: &Terrain, x: f64, y: f64) -> Option<Surface> {
    let at = position([x, y, 0.0]);
    terrain.surfaces_at(at.x, at.y).into_iter().next()
}

fn surface(elevation: f64, material: Material) -> Surface {
    Surface {
        elevation: position([0.0, 0.0, elevation]).z,
        material,
    }
}

#[test]
fn the_room_has_its_floor_walls_and_steps() {
    let room = dungeon_room();

    assert_eq!(
        top_at(&room, 3.5, 3.5),
        Some(surface(0.0, Material::Soil)),
        "floor"
    );
    assert_eq!(
        top_at(&room, 0.5, 0.5),
        Some(surface(2.0, Material::Rock)),
        "corner wall"
    );
    assert_eq!(
        top_at(&room, 4.5, 7.5),
        Some(surface(2.0, Material::Rock)),
        "far wall"
    );
    assert_eq!(
        top_at(&room, 6.5, 3.5),
        Some(surface(0.5, Material::Rock)),
        "lower step"
    );
    assert_eq!(
        top_at(&room, 8.5, 1.5),
        Some(surface(1.0, Material::Rock)),
        "upper step"
    );
    assert_eq!(
        top_at(&room, 2.5, 5.5),
        Some(surface(0.25, Material::Soil)),
        "soil bed"
    );
}

#[test]
fn the_room_is_stored_at_sights_spacing() {
    // Until acuity (slice 4), sight sees only terrain stored at its own spacing.
    assert_eq!(dungeon_room().spacing(), form::sample_spacing());
}
