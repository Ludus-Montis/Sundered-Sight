use std::num::NonZeroU32;

use super::TurnRate;

#[test]
fn whole_degrees_a_second_are_a_share_of_a_turn() {
    let rate = TurnRate::from_degrees_per_second(NonZeroU32::MIN.saturating_add(89));
    assert!((rate.turns_per_second() - 0.25).abs() < 1e-12);
}
