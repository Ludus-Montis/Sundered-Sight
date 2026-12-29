use super::Acuity;

/// One creature's sense, as an ability (Decision 0018-2): everything about how it perceives
/// with it, so two creatures' touch, or sight, can differ. Acuity now; range and the rest join
/// as a rule reads them.
///
/// Held by the creature's `Physique` for now. With anatomy (#141) each moves onto the body part
/// that senses (owner, 2026-12-29): sight's on the eyes, touch's on each part's skin, dulled by
/// what covers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SenseAbility {
    /// How finely it tells apart what it perceives.
    pub acuity: Acuity,
}
