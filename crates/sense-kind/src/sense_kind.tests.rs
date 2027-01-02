//! Decision 0169-6: `SenseKind::ALL` is the one list of senses, so it must hold each once.

use super::SenseKind;

#[test]
fn every_sense_is_listed_once() {
    // A sense added to the enum fails to compile here until it is placed, so it can't be left
    // out of `ALL` unnoticed.
    let place = |sense: SenseKind| match sense {
        SenseKind::Sight => 0,
        SenseKind::Touch => 1,
        SenseKind::Echolocation => 2,
        SenseKind::Body => 3,
    };
    for (at, &sense) in SenseKind::ALL.iter().enumerate() {
        assert_eq!(place(sense), at, "{sense:?} out of place in ALL");
    }
    let listed = SenseKind::ALL.map(place);
    assert_eq!(listed, [0, 1, 2, 3], "each sense once");
}
