/// A cue a sense reports about its subject, such as how hard it feels: a cue, never an
/// interpretation of it (Decision 0021-1).
///
/// No sense reports features yet; the first, hardness, arrives in 3b.
#[expect(
    clippy::empty_enums,
    reason = "the first feature, hardness, arrives in 3b"
)]
#[derive(Clone, Debug, PartialEq)]
pub enum Feature {}
