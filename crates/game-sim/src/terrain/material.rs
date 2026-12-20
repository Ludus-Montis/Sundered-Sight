/// The material of a terrain surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Material {
    /// Loose earth.
    Soil,
    /// Solid stone.
    Rock,
}
