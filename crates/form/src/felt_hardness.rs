/// How hard something felt: a band on the hardness scale from 0 to 10 (Decisions 0094-3,
/// 0130-3), as wide as the touch that felt it could tell. Held in whole tenths of the scale,
/// so bands compare and order exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FeltHardness {
    /// Where the band starts, in tenths of the scale.
    from: u8,
    /// Where it ends, in tenths, above `from`.
    to: u8,
}

impl FeltHardness {
    /// The band from `from` to `to` on the scale, each rounded to the nearest tenth; `None`
    /// unless 0 ≤ `from` < `to` ≤ 10 once rounded.
    pub fn between(from: f64, to: f64) -> Option<FeltHardness> {
        let (from, to) = (tenths(from)?, tenths(to)?);
        (from < to).then_some(FeltHardness { from, to })
    }

    /// Where the band starts on the scale.
    pub fn from(self) -> f64 {
        f64::from(self.from) / 10.0
    }

    /// Where the band ends on the scale.
    pub fn to(self) -> f64 {
        f64::from(self.to) / 10.0
    }

    /// Halfway between where it starts and ends.
    pub fn middle(self) -> f64 {
        f64::midpoint(self.from(), self.to())
    }
}

/// `scale` in whole tenths, if it lies on the scale from 0 to 10 once rounded.
fn tenths(scale: f64) -> Option<u8> {
    let tenths = (scale * 10.0).round();
    if !(0.0..=100.0).contains(&tenths) {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole number from 0 to 100, checked above"
    )]
    Some(tenths as u8)
}
