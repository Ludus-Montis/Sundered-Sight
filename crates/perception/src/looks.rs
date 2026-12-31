use form::Feature;
use view::BeliefId;

use crate::Knowledge;

/// The looks the character has seen, each matched once against what it knows (Decision
/// 0130-5 point 5). Few: a look is a distinct set of features, not a place.
#[derive(Default)]
pub(crate) struct Looks {
    held: Vec<Look>,
}

/// One look, and what it may be.
pub(crate) struct Look {
    /// The look, as sight made it out.
    pub(crate) features: Vec<Feature>,
    /// Its belief.
    pub(crate) belief: BeliefId,
    /// What sight took it to be when first matched (Decision 0130-5 point 8): its one
    /// candidate, or none.
    pub(crate) guess: Option<usize>,
    /// What else it may be: its other candidates, then the kinds surprises on it taught.
    pub(crate) others: Vec<usize>,
    /// What it was last felt as, once felt (Decision 0130-9): the kind the last patch on it was
    /// taken to be, and what was felt there.
    pub(crate) felt: Option<(usize, Vec<Feature>)>,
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
    /// `features` matched against `knowledge`, as belief `belief`: its guess is its one
    /// candidate; with several or none it has no guess, and they are its others.
    pub(crate) fn matched(features: &[Feature], belief: BeliefId, knowledge: &Knowledge) -> Look {
        let candidates = knowledge.candidates(features);
        let (guess, others) = match candidates.as_slice() {
            [only] => (Some(*only), Vec::new()),
            _ => (None, candidates),
        };
        Look {
            features: features.to_vec(),
            belief,
            guess,
            others,
            felt: None,
        }
    }

    /// What it is taken to be: what it was last felt as, else what sight took it to be.
    pub(crate) fn taken_as(&self) -> Option<usize> {
        self.felt.as_ref().map(|(kind, _)| *kind).or(self.guess)
    }

    /// Everything it may be: sight's guess, then its others.
    pub(crate) fn candidates(&self) -> impl Iterator<Item = usize> + '_ {
        self.guess.into_iter().chain(self.others.iter().copied())
    }
}
