// THROWAWAY until 3b.1: appearance as data (Decision 0021-3) replaces this stand-in.
/// How a solid sample looks: a stand-in for appearance, mapped from material inside sight,
/// so that material never leaves sight (spec 0006, 3a.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Like soil.
    Earthy,
    /// Like rock.
    Stony,
}
