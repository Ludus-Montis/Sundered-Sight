use form::Look;

use crate::shapes::Fill;

/// Spec 0003's room as `apps/game` builds it (its `FILLS`): a soil floor with its top at
/// 0 m, rock walls 1 m thick rising to 2 m, two rock steps (0.5 m and 1 m) and a raised soil
/// bed. A copy, not a dependency on `game`, so the benchmark stays put while the game's
/// content changes (#109).
pub(crate) fn fills() -> Vec<Fill> {
    let fill = |min, max, look| Fill::Box { min, max, look };
    vec![
        fill([0.0, 0.0, -0.5], [10.0, 8.0, 0.0], Look::Earthy),
        fill([0.0, 0.0, 0.0], [10.0, 1.0, 2.0], Look::Stony),
        fill([0.0, 7.0, 0.0], [10.0, 8.0, 2.0], Look::Stony),
        fill([0.0, 1.0, 0.0], [1.0, 7.0, 2.0], Look::Stony),
        fill([9.0, 1.0, 0.0], [10.0, 7.0, 2.0], Look::Stony),
        fill([6.0, 1.0, 0.0], [9.0, 4.0, 0.5], Look::Stony),
        fill([7.0, 1.0, 0.0], [9.0, 2.0, 1.0], Look::Stony),
        fill([2.0, 5.0, 0.0], [4.0, 6.0, 0.25], Look::Earthy),
    ]
}
