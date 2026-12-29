use crate::colours::{EARTH, STONE};

use crate::shapes::Fill;

/// Spec 0003's room as `apps/game` builds it (its `FILLS`): a soil floor with its top at
/// 0 m, rock walls 1 m thick rising to 2 m, two rock steps (0.5 m and 1 m) and a raised soil
/// bed. A copy, not a dependency on `game`, so the benchmark stays put while the game's
/// content changes (#109).
pub(crate) fn fills() -> Vec<Fill> {
    let fill = |min, max, colour| Fill::Box { min, max, colour };
    vec![
        fill([0.0, 0.0, -0.5], [10.0, 8.0, 0.0], EARTH),
        fill([0.0, 0.0, 0.0], [10.0, 1.0, 2.0], STONE),
        fill([0.0, 7.0, 0.0], [10.0, 8.0, 2.0], STONE),
        fill([0.0, 1.0, 0.0], [1.0, 7.0, 2.0], STONE),
        fill([9.0, 1.0, 0.0], [10.0, 7.0, 2.0], STONE),
        fill([6.0, 1.0, 0.0], [9.0, 4.0, 0.5], STONE),
        fill([7.0, 1.0, 0.0], [9.0, 2.0, 1.0], STONE),
        fill([2.0, 5.0, 0.0], [4.0, 6.0, 0.25], EARTH),
    ]
}
