//! Decision 0169-1: `Property::ALL` is the one list of properties, so it must hold each once.

use super::Property;

#[test]
fn every_property_is_listed_once() {
    // A property added to the enum fails to compile here until it is placed, so it can't be
    // left out of `ALL` unnoticed.
    let place = |property: Property| match property {
        Property::Hardness => 0,
        Property::Roughness => 1,
        Property::Coarseness => 2,
        Property::Slipperiness => 3,
    };
    for (at, &property) in Property::ALL.iter().enumerate() {
        assert_eq!(place(property), at, "{property:?} out of place in ALL");
    }
    let listed = Property::ALL.map(place);
    assert_eq!(listed, [0, 1, 2, 3], "each property once");
}
