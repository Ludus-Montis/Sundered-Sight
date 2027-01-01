/// Why a change of velocity can't give an acceleration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccelerationError {
    /// It took no time.
    NoTime,
}
