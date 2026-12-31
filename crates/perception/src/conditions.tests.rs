//! Decision 0169-2: each sense ranks the conditions it made something out under, and only a
//! better one replaces a finding held.

use super::*;

/// Made out with bands `finest` of the scale wide at the narrowest.
fn finest(finest: f64) -> Conditions {
    Conditions { finest }
}

#[test]
fn each_sense_takes_finer_as_better_and_a_tie_as_not() {
    for sense in [SenseKind::Sight, SenseKind::Touch, SenseKind::Echolocation] {
        let (fine, coarse) = (finest(0.125), finest(0.25));
        assert!(sense.better(fine, coarse), "{sense:?}: finer beats coarser");
        assert!(!sense.better(coarse, fine), "{sense:?}: coarser doesn't");
        assert!(
            !sense.better(fine, fine),
            "{sense:?}: a tie keeps what is held"
        );
    }
}
