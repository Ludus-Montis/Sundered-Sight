use std::num::NonZeroU16;

/// Where a sense placed a property on its range (Decision 0130-3): some of the even bands it
/// tells apart, as many as its acuity counts. Any sense and any banded property can use it;
/// which property is the feature's kind, which sense is the observation's. Held in lowest
/// terms, so the same stretch of the range is one value whatever the count, and reports of
/// different acuity compare exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Bands {
    /// The first band.
    from: u16,
    /// The band after the last one: above `from`, at most `of`.
    to: u16,
    /// How many bands split the range.
    of: NonZeroU16,
}

impl Bands {
    /// Bands `from` up to, not including, `to`, of `of` even bands; `None` unless
    /// `from` < `to` ≤ `of`.
    pub fn new(from: u16, to: u16, of: NonZeroU16) -> Option<Bands> {
        if from >= to || to > of.get() {
            return None;
        }
        let common = gcd(gcd(from, to), of.get());
        Some(Bands {
            from: from / common,
            to: to / common,
            of: NonZeroU16::new(of.get() / common)?,
        })
    }

    /// Where they start, as a fraction of the range from 0 to 1.
    pub fn from(self) -> f64 {
        self.fraction(self.from)
    }

    /// Where they end, as a fraction of the range.
    pub fn to(self) -> f64 {
        self.fraction(self.to)
    }

    /// Halfway between where they start and end, as a fraction of the range.
    pub fn middle(self) -> f64 {
        f64::midpoint(self.from(), self.to())
    }

    /// Whether they overlap the range from `from` to `to`, fractions of the scale: some of the
    /// range lies within them, and touching only at an edge doesn't count (spec 0130, 3b.3b
    /// settled point 4).
    pub fn fits(self, from: f64, to: f64) -> bool {
        self.from() < to && self.to() > from
    }

    /// Where the edge before band `index` lies, as a fraction of the range.
    fn fraction(self, index: u16) -> f64 {
        f64::from(index) / f64::from(self.of.get())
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
