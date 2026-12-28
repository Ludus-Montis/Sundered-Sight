/// A colour as 8-bit sRGB, the way it is authored (`"#rrggbb"`) and held as truth
/// (Decision 0094-2). What sight reports of it is a perceived colour, never this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SrgbColour {
    /// Red, 0 to 255.
    pub red: u8,
    /// Green, 0 to 255.
    pub green: u8,
    /// Blue, 0 to 255.
    pub blue: u8,
}
