/// The material of a terrain surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Material {
    // For Review: taking these as placeholders for now, rock may not be enough on its own? picturing either implementations to provide material statistics, or we could keep them separate?
    /// Loose earth.
    Soil,
    /// Solid stone.
    Rock,
}
