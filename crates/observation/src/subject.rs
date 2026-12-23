use super::PresenceNumber;

/// What an observation is about, as its observer knows it: never a true identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    /// Something present, told apart from others by its observer's presence number.
    Presence(PresenceNumber),
}
