/// The one who perceives: whose observation it is.
///
/// Opaque: the simulation makes one for each entity that perceives, and nothing outside
/// it can tell which entity it stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObserverId(u64);

impl ObserverId {
    /// The observer numbered `id`.
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}
