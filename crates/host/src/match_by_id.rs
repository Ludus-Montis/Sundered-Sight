use std::cmp::Ordering;

use view::BeliefId;

/// What became of one id when a sequence from before meets one from now.
#[derive(Debug, PartialEq)]
pub(crate) enum Matched<A, B> {
    /// Only before: no longer held.
    Gone(BeliefId, A),
    /// In both.
    Retained(BeliefId, A, B),
    /// Only now: held for the first time.
    New(BeliefId, B),
}

/// Walks `before` and `now` together, like a merge, and says for each id whether it is
/// gone, retained or new, in `BeliefId` order (Decision 0095-3).
///
/// Both must come in `BeliefId` order with no id twice, as `Perception::beliefs` gives
/// them and as `host` keeps what it held. That rule lives here, so every walk over beliefs
/// from one tick or frame to the next follows it.
///
/// Cost: O(n + m) in n ids before and m now, each visited once; nothing is allocated.
pub(crate) fn match_by_id<A, B>(
    before: impl Iterator<Item = (BeliefId, A)>,
    now: impl Iterator<Item = (BeliefId, B)>,
) -> impl Iterator<Item = Matched<A, B>> {
    let (mut before, mut now) = (before.peekable(), now.peekable());
    std::iter::from_fn(move || {
        let order = match (before.peek(), now.peek()) {
            (None, None) => return None,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some((old, _)), Some((new, _))) => old.cmp(new),
        };
        match order {
            Ordering::Less => before.next().map(|(id, a)| Matched::Gone(id, a)),
            Ordering::Greater => now.next().map(|(id, b)| Matched::New(id, b)),
            Ordering::Equal => {
                let (id, a) = before.next()?;
                let (_, b) = now.next()?;
                Some(Matched::Retained(id, a, b))
            }
        }
    })
}

#[cfg(test)]
#[path = "match_by_id.tests.rs"]
mod tests;
