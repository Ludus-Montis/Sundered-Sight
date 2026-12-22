/// An observer's own name for something it perceives, meaningful only to that observer.
///
/// Each observer numbers what it sees by first sighting, so one seen later has a greater
/// handle, and two observers may give the same thing different handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TrackingHandle(u64);

impl TrackingHandle {
    /// The handle numbered `id`.
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}
