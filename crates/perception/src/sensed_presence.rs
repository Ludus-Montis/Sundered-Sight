use observation::{PresenceNumber, SenseKind};

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct SensedPresence {
    sense: SenseKind,
    presence_number: PresenceNumber,
}
