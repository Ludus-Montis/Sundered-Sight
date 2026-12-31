use form::{Feature, SenseKind};

/// What one sense made out of something: the sense, and the features it reported. Perception
/// takes the sense from the observation, never assuming which sense makes out what (Decision
/// 0130-11).
#[derive(Clone, Copy, Debug)]
pub(crate) struct MadeOut<'a> {
    /// The sense that made it out.
    pub(crate) by: SenseKind,
    /// What it made out.
    pub(crate) features: &'a [Feature],
}
