use form::Feature;
use observation::ContactPart;
use quantities::spatial::{WorldDistance, WorldPosition};

/// How far a patch reaches: a contact by the same part within it, made out the same, is that
/// patch (Decision 0130-3).
pub(crate) const PATCH: WorldDistance = WorldDistance::from_centimetres(50);

/// The patches of surfaces a character has made out, as perception judges what is new: where
/// each is, which part of the body met it and what was made out there. Touch makes them in
/// 3b.2. Private to perception; each patch's belief is kept beside its other beliefs.
#[derive(Default)]
pub(crate) struct Patches {
    held: Vec<Held>,
}

/// One patch, as perception keeps it.
struct Held {
    part: ContactPart,
    at: WorldPosition,
    features: Vec<Feature>,
}

impl Patches {
    /// Whether a contact by `part` at `at`, made out as `features`, is a new patch, and if so
    /// whether it stands out; `None` if it is a patch already held. It is held if the nearest
    /// patch the same part met is within a patch's size and made out the same. A new patch stands
    /// out if it was made out differently from the nearest patch the same part met, or, while
    /// that part has met nothing, from the nearest of any part; the very first stands out.
    ///
    /// Cost: O(n) in n patches held, for two walks over them; no allocation. A room's patches
    /// are a few hundred at most; past that they are indexed by place (Decision 0130-3).
    pub(crate) fn judge(
        &self,
        part: ContactPart,
        at: WorldPosition,
        features: &[Feature],
    ) -> Option<bool> {
        let own = self.nearest(at, |held| held.part == part);
        if let Some((held, distance)) = own
            && distance <= PATCH
            && held.features == features
        {
            return None;
        }
        let compared = own.or_else(|| self.nearest(at, |_| true));
        Some(compared.is_none_or(|(held, _)| held.features != features))
    }

    /// Holds a new patch.
    pub(crate) fn hold(&mut self, part: ContactPart, at: WorldPosition, features: Vec<Feature>) {
        self.held.push(Held { part, at, features });
    }

    /// The nearest patch to `at` of those `chosen`, and how far it is.
    fn nearest(
        &self,
        at: WorldPosition,
        chosen: impl Fn(&Held) -> bool,
    ) -> Option<(&Held, WorldDistance)> {
        self.held
            .iter()
            .filter(|held| chosen(held))
            .map(|held| (held, held.at.distance_to(at)))
            .min_by(|(_, a), (_, b)| a.metres().total_cmp(&b.metres()))
    }
}
