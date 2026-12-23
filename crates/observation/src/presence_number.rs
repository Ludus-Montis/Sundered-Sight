/// An observer's own number for a presence it follows, meaningful only to that observer and
/// that sense: never the presence's true identity (Decisions 0021-1, 0086-2).
///
/// Each sense numbers what it notices by first notice, so a presence noticed later has a
/// greater number, and two observers may give the same thing different numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PresenceNumber(u64);

impl PresenceNumber {
    /// Presence number `number`.
    pub fn new(number: u64) -> Self {
        Self(number)
    }
}
