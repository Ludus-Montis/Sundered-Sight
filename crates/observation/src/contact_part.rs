// THROWAWAY until #141: a body-part id, once anatomy gives the body parts that touch; the
// capsule body has only its feet and its side.
/// Which part of the body made a contact: the observer knows whether its feet or its side met
/// something, though not what it is (Decision 0130-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ContactPart {
    /// The feet, on the ground they stand on.
    Underfoot,
    /// The body's side, against what stopped it.
    Body,
}
