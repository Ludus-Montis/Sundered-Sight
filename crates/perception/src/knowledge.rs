use std::collections::BTreeMap;

use form::{Feature, Property, SenseKind};
use view::{KindId, KnownKind};

use crate::{KnowledgeError, Range, TaughtKind, knowledge::kind::banded, made_out::MadeOut};

pub(crate) mod fit;
pub(crate) mod kind;
pub(crate) mod knowledge_error;
pub(crate) mod range;
pub(crate) mod taught_kind;

use kind::Kind;

/// The kinds a character knows (Decision 0130-5 points 1 to 3), by index: a kind's
/// [`KindId`] is its index, in the order it was taught or learned.
#[derive(Clone, Debug, Default)]
pub struct Knowledge {
    kinds: Vec<Kind>,
}

impl Knowledge {
    /// What a character knows at the start: `kinds`, each linked to its broader kind by
    /// label. The labels aren't kept.
    ///
    /// Cost: O(n log n) in n kinds to link them, and O(n²) at worst to find a cycle, walking
    /// each kind's broader kinds; done once, at start, over a handful.
    ///
    /// # Errors
    /// - [`KnowledgeError::DuplicateLabel`] if two kinds share a label.
    /// - [`KnowledgeError::UnknownBroader`] if a `kind_of` names no kind.
    /// - [`KnowledgeError::Cycle`] if a kind is, through its broader kinds, a kind of itself.
    /// - [`KnowledgeError::RangedCategory`] if a kind with kinds under it states a range.
    pub fn new(kinds: Vec<TaughtKind>) -> Result<Knowledge, KnowledgeError> {
        let index = labelled(&kinds)?;
        let broaders = kinds
            .iter()
            .map(|kind| broader_in(&index, kind))
            .collect::<Result<Vec<_>, _>>()?;
        let (mut labels, mut known) = (Vec::new(), Vec::new());
        for (kind, broader) in kinds.into_iter().zip(broaders) {
            known.push(Kind::new(
                Some(kind.name),
                broader,
                kind.ranges,
                kind.by_sense,
            ));
            labels.push(kind.label);
        }
        let knowledge = Knowledge { kinds: known };
        match knowledge.first_flaw(&labels) {
            Some(flaw) => Err(flaw),
            None => Ok(knowledge),
        }
    }

    /// The first thing wrong with the kinds as taught, labelled `labels` in order: a kind of
    /// itself, or a category stating a range.
    ///
    /// Cost: O(n²) at worst in n kinds, walking each kind's broader kinds and seeking any
    /// under it; once, at start.
    fn first_flaw(&self, labels: &[String]) -> Option<KnowledgeError> {
        let labelled = || labels.iter().zip(0..);
        let cycle = labelled().find(|&(_, at)| self.in_a_cycle(at));
        let ranged = || {
            labelled().find(|&(_, at)| {
                self.is_category(at) && self.kind(at).is_some_and(Kind::states_ranges)
            })
        };
        match (cycle, ranged()) {
            (Some((label, _)), _) => Some(KnowledgeError::Cycle(label.clone())),
            (None, Some((label, _))) => Some(KnowledgeError::RangedCategory(label.clone())),
            (None, None) => None,
        }
    }

    /// The kind at `index`.
    pub(crate) fn kind(&self, index: usize) -> Option<&Kind> {
        self.kinds.get(index)
    }

    /// The kind at `index`, as a reading names it.
    pub(crate) fn known(&self, index: usize) -> Option<KnownKind> {
        let kind = self.kind(index)?;
        Some(KnownKind {
            id: KindId::new(u64::try_from(index).ok()?),
            name: kind.name.clone(),
            apart: kind.apart.clone(),
        })
    }

    /// What `features`, as `sense` made them out, are taken to be (Decision 0130-5 point 5;
    /// Decision 0130-11): the one kind they fit, as the guess, and no others; with several or
    /// none, no guess, and all of them as others.
    ///
    /// Cost: as [`Knowledge::candidates`] says.
    pub(crate) fn guessed(
        &self,
        sense: SenseKind,
        features: &[Feature],
    ) -> (Option<usize>, Vec<usize>) {
        let candidates = self.candidates(sense, features);
        match candidates.as_slice() {
            [only] => (Some(*only), Vec::new()),
            _ => (None, candidates),
        }
    }

    /// The kinds `features` fit for `sense`, in the order known, less any broader than another
    /// of them (spec 0130, 3b.3b settled point 9).
    ///
    /// Cost: n fits, each O(n²) to find what a category spans and O(f · s · r) to fit it, as
    /// [`Knowledge::fit`] says: O(n³) at worst over n kinds. Then O(c² · d) to drop broader
    /// ones among c candidates d kinds deep. Cubic, but n is the handful of kinds a character
    /// knows, and this runs once per look as it is first matched, per patch on no look, and
    /// once per look when a kind is learned; never per tick. Keeping each category's kinds as
    /// learning adds them would make it O(n · f) again (Decision 0169-4's premortem).
    fn candidates(&self, sense: SenseKind, features: &[Feature]) -> Vec<usize> {
        let fitting = (0..self.kinds.len())
            .filter(|&at| self.fit(at, sense, features).is_match())
            .collect::<Vec<_>>();
        fitting
            .iter()
            .copied()
            .filter(|&at| !fitting.iter().any(|&other| self.is_broader(at, other)))
            .collect()
    }

    /// The nearest kind broader than every one of `kinds`, if they share one.
    ///
    /// Cost: O(d · k · d) in k kinds d deep; a handful.
    pub(crate) fn broader_of_all(&self, kinds: &[usize]) -> Option<usize> {
        let (&first, rest) = kinds.split_first()?;
        self.broader_kinds(first)
            .find(|&broader| rest.iter().all(|&kind| self.is_broader(broader, kind)))
    }

    /// Learns a kind from a surprise (Decision 0130-5 point 7): it is allowed what `look` and
    /// `found` made out, each by its own sense, set apart by what `expected` didn't allow of
    /// `found`, and goes under `expected`'s broader kind, or, where it has none, under a new
    /// unnamed kind over both. Its index.
    pub(crate) fn learn(
        &mut self,
        look: MadeOut<'_>,
        found: MadeOut<'_>,
        expected: usize,
    ) -> usize {
        let Some(was) = self.kind(expected) else {
            return self.push(Kind::new(None, None, Vec::new(), Vec::new()));
        };
        let apart = found
            .features
            .iter()
            .copied()
            .filter(|&feature| self.fit(expected, found.by, &[feature]).contradicts())
            .collect();
        let broader = if let Some(broader) = was.broader {
            broader
        } else {
            self.form_broader_over(expected)
        };
        let mut ranges = allowed(look.by, look.features);
        ranges.extend(allowed(found.by, found.features));
        let mut learned = Kind::new(None, Some(broader), Vec::new(), ranges);
        learned.apart = apart;
        self.push(learned)
    }

    /// Forms an unnamed kind over `kind`, which had no broader kind, and gives its index.
    fn form_broader_over(&mut self, kind: usize) -> usize {
        let over = self.push(Kind::new(None, None, Vec::new(), Vec::new()));
        if let Some(under) = self.kinds.get_mut(kind) {
            under.broader = Some(over);
        }
        over
    }

    /// Holds `kind`, and gives its index.
    fn push(&mut self, kind: Kind) -> usize {
        self.kinds.push(kind);
        self.kinds.len() - 1
    }

    /// The kinds `kind` is a kind of, nearest first. Stops after as many steps as there are
    /// kinds, so a cycle can't run it forever.
    fn broader_kinds(&self, kind: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(self.kind(kind).and_then(|k| k.broader), |&at| {
            self.kind(at).and_then(|k| k.broader)
        })
        .take(self.kinds.len())
    }

    /// Whether `broader` is, through its broader kinds, what `kind` is a kind of.
    fn is_broader(&self, broader: usize, kind: usize) -> bool {
        self.broader_kinds(kind).any(|at| at == broader)
    }

    /// Whether `kind` is, through its broader kinds, a kind of itself.
    fn in_a_cycle(&self, kind: usize) -> bool {
        self.is_broader(kind, kind)
    }
}

/// Each kind's index by its label.
///
/// # Errors
/// - [`KnowledgeError::DuplicateLabel`] if two kinds share a label.
fn labelled(kinds: &[TaughtKind]) -> Result<BTreeMap<&str, usize>, KnowledgeError> {
    let mut index = BTreeMap::new();
    for (at, kind) in kinds.iter().enumerate() {
        if index.insert(kind.label.as_str(), at).is_some() {
            return Err(KnowledgeError::DuplicateLabel(kind.label.clone()));
        }
    }
    Ok(index)
}

/// The index of the kind `kind` is a kind of, in `index`.
///
/// # Errors
/// - [`KnowledgeError::UnknownBroader`] if it names no kind.
fn broader_in(
    index: &BTreeMap<&str, usize>,
    kind: &TaughtKind,
) -> Result<Option<usize>, KnowledgeError> {
    let Some(label) = &kind.kind_of else {
        return Ok(None);
    };
    let unknown = || KnowledgeError::UnknownBroader {
        kind: kind.label.clone(),
        broader: label.clone(),
    };
    index
        .get(label.as_str())
        .copied()
        .map(Some)
        .ok_or_else(unknown)
}

/// The ranges `sense` made out in `features`: exactly their bands, for a kind learned from
/// them.
fn allowed(sense: SenseKind, features: &[Feature]) -> Vec<(SenseKind, Property, Range)> {
    features
        .iter()
        .filter_map(|&feature| banded(feature))
        .filter_map(|(property, bands)| {
            Some((sense, property, Range::new(bands.from(), bands.to())?))
        })
        .collect()
}
