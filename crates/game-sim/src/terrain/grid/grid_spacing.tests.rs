use super::{GridSpacing, TerrainError};
use crate::spatial::{WorldCoordinate, WorldDistance};

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a valid distance")
}

#[test]
fn accepts_the_lower_bound_itself() {
    let spacing = GridSpacing::new(distance(GridSpacing::LOWER_BOUND));

    assert_eq!(
        spacing.map(GridSpacing::metres),
        Ok(GridSpacing::LOWER_BOUND)
    );
}

#[test]
fn rejects_the_next_value_below_the_lower_bound() {
    let just_below = f64::from_bits(GridSpacing::LOWER_BOUND.to_bits() - 1);

    assert_eq!(
        GridSpacing::new(distance(just_below)),
        Err(TerrainError::TooFine)
    );
}

#[test]
fn zero_is_zero_spacing_rather_than_too_fine() {
    assert_eq!(
        GridSpacing::new(WorldDistance::ZERO),
        Err(TerrainError::ZeroSpacing)
    );
}

#[test]
fn the_world_limit_at_the_lower_bound_fits_in_an_index() {
    // The bound exists so `Grid::index_below` never saturates inside the world.
    let indices = WorldCoordinate::LIMIT_METRES / GridSpacing::LOWER_BOUND;

    assert!(indices < 9.2e18, "{indices} grid steps would overflow i64");
}

#[test]
fn metres_reads_back_the_spacing() {
    assert_eq!(
        GridSpacing::new(distance(0.25)).map(GridSpacing::metres),
        Ok(0.25)
    );
}
