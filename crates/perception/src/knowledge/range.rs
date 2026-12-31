/// A stretch of a property's scale, as fractions from 0 to 1: what a kind allows of that
/// property (Decision 0130-5 point 1). It rises, so it is never empty.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    from: f64,
    to: f64,
}

impl Range {
    /// The range from `from` to `to`; `None` unless 0 ≤ `from` < `to` ≤ 1, which also refuses
    /// NaN.
    pub fn new(from: f64, to: f64) -> Option<Range> {
        (0.0 <= from && from < to && to <= 1.0).then_some(Range { from, to })
    }

    /// Where it starts.
    pub fn from(self) -> f64 {
        self.from
    }

    /// Where it ends.
    pub fn to(self) -> f64 {
        self.to
    }
}

impl Range {
    /// The least range holding both it and `other`: what a category spans of the two.
    pub(crate) fn hull(self, other: Range) -> Range {
        Range {
            from: self.from.min(other.from),
            to: self.to.max(other.to),
        }
    }
}
