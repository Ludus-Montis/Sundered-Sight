use std::collections::BTreeMap;

use form::{Feature, SenseKind};
use view::BeliefId;

use crate::{
    Knowledge,
    conditions::{CompareConditions, Conditions},
    made_out::MadeOut,
};

/// The looks the character has seen, each matched once against what it knows (Decision
/// 0130-5 point 5). Few: a look is a distinct set of features, not a place.
#[derive(Default)]
pub(crate) struct Looks {
    held: Vec<Look>,
}

/// One look, and what it may be.
pub(crate) struct Look {
    /// The look, as its sense made it out.
    pub(crate) features: Vec<Feature>,
    /// The sense that made it out: the sense of the place observation it came in.
    pub(crate) by: SenseKind,
    /// Its belief.
    pub(crate) belief: BeliefId,
    /// What its sense took it to be when first matched (Decision 0130-5 point 8): its one
    /// candidate, or none.
    pub(crate) guess: Option<usize>,
    /// What else it may be: its other candidates, then the kinds surprises on it taught.
    pub(crate) others: Vec<usize>,
    /// What each later sense found it to be (Decisions 0130-9 to 0130-11, 0169-2): the kind a
    /// patch of it was taken to be, made out under that sense's best conditions so far.
    pub(crate) found: BTreeMap<SenseKind, Finding>,
}

/// One sense's finding on a look: the kind a patch was taken to be, and the conditions it
/// was made out under.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Finding {
    pub(crate) kind: usize,
    pub(crate) conditions: Conditions,
}

impl Looks {
    /// The look with exactly `features`.
    ///
    /// Cost: O(l · f) in l looks held of f features: a handful.
    pub(crate) fn get(&self, features: &[Feature]) -> Option<&Look> {
        self.held.iter().find(|look| look.features == features)
    }

    /// The look with exactly `features`, to change.
    pub(crate) fn get_mut(&mut self, features: &[Feature]) -> Option<&mut Look> {
        self.held.iter_mut().find(|look| look.features == features)
    }

    /// Every look held.
    pub(crate) fn each(&self) -> impl Iterator<Item = &Look> {
        self.held.iter()
    }

    /// Holds `look`.
    pub(crate) fn hold(&mut self, look: Look) {
        self.held.push(look);
    }
}

impl Look {
    /// What `made` made out, matched against `knowledge`, as belief `belief`: its guess is its one
    /// candidate; with several or none it has no guess, and they are its others.
    pub(crate) fn matched(made: MadeOut<'_>, belief: BeliefId, knowledge: &Knowledge) -> Look {
        let (guess, others) = knowledge.guessed(made.by, made.features);
        Look {
            features: made.features.to_vec(),
            by: made.by,
            belief,
            guess,
            others,
            found: BTreeMap::new(),
        }
    }

    /// What `sense` expects it to be: what that sense found it to be, else what the look's own
    /// sense took it to be (Decision 0169-2), so senses don't judge each other's findings.
    pub(crate) fn taken_as(&self, sense: SenseKind) -> Option<usize> {
        self.found
            .get(&sense)
            .map(|finding| finding.kind)
            .or(self.guess)
    }

    /// Holds that `made` found it to be `kind`, unless that sense's finding already held was
    /// made out under conditions as good; whether the finding changed.
    pub(crate) fn find(&mut self, kind: usize, made: MadeOut<'_>) -> bool {
        let conditions = Conditions::of(made);
        let better = self
            .found
            .get(&made.by)
            .is_none_or(|held| made.by.better(conditions, held.conditions));
        if better {
            self.found.insert(made.by, Finding { kind, conditions });
        }
        better
    }

    /// Each later sense's found kind.
    pub(crate) fn found_kinds(&self) -> BTreeMap<SenseKind, usize> {
        self.found
            .iter()
            .map(|(&sense, finding)| (sense, finding.kind))
            .collect()
    }

    /// What its sense made out.
    pub(crate) fn made_out(&self) -> MadeOut<'_> {
        MadeOut {
            by: self.by,
            features: &self.features,
        }
    }

    /// Everything it may be: its guess, then its others.
    pub(crate) fn candidates(&self) -> impl Iterator<Item = usize> + '_ {
        self.guess.into_iter().chain(self.others.iter().copied())
    }
}
