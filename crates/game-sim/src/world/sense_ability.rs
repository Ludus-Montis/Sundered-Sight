use super::Acuity;

/// One creature's sense, as an ability (Decision 0018-2): everything about how it perceives
/// with it, so two creatures' touch, or sight, can differ. Acuity now; range and the rest join
/// as a rule reads them.
///
/// An ability is a capacity and how good it is, never a power granted: a creature has it for
/// having the sense, from its body and later its skill and conditions, and every sense is read
/// as its effective ability through [`World::ability`](super::World::ability) (owner,
/// 2026-12-31). A power used on purpose, if gameplay adds one, takes another word.
///
/// Held by the creature's `Physique` for now. With anatomy (#141) each moves onto the body part
/// that senses (owner, 2026-12-29): sight's on the eyes, touch's on each part's skin, dulled by
/// what covers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SenseAbility {
    /// How finely it tells apart what it perceives.
    pub acuity: Acuity,
}
