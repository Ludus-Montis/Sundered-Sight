use std::num::NonZeroU16;

/// How hard something felt (Decisions 0094-3, 0130-3): some of the even bands a touch tells
/// apart on the hardness scale from 0 to 10, as many as its acuity counts. Held in lowest
/// terms, so the same stretch of the scale is one band whatever the count, and touches of
/// different acuity compare exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FeltHardness {
    /// The first band felt.
    from: u16,
    /// The band after the last one felt: above `from`, at most `of`.
    to: u16,
    /// How many bands split the scale.
    of: NonZeroU16,
}

impl FeltHardness {
    /// Bands `from` up to, not including, `to`, of `of` even bands; `None` unless
    /// `from` < `to` ≤ `of`.
    pub fn bands(from: u16, to: u16, of: NonZeroU16) -> Option<FeltHardness> {
        if from >= to || to > of.get() {
            return None;
        }
        let common = gcd(gcd(from, to), of.get());
        Some(FeltHardness {
            from: from / common,
            to: to / common,
            of: NonZeroU16::new(of.get() / common)?,
        })
    }

    /// Where the band starts on the scale.
    pub fn from(self) -> f64 {
        self.on_scale(self.from)
    }

    /// Where it ends on the scale.
    pub fn to(self) -> f64 {
        self.on_scale(self.to)
    }

    /// Halfway between where it starts and ends.
    pub fn middle(self) -> f64 {
        f64::midpoint(self.from(), self.to())
    }

    /// Where the edge before band `index` lies on the scale.
    fn on_scale(self, index: u16) -> f64 {
        10.0 * f64::from(index) / f64::from(self.of.get())
    }
}

/// The greatest common divisor of `a` and `b`, by Euclid's algorithm; `a` if `b` is 0.
///
/// Cost: O(log min(a, b)) steps.
fn gcd(a: u16, b: u16) -> u16 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
