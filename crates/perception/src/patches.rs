use std::collections::BTreeMap;

use form::{Feature, RegionIndex};
use observation::{ContactPart, SenseKind};
use quantities::spatial::{WorldDistance, WorldPosition};

/// How far a patch reaches: a contact by the same part within it, made out the same, is that
/// patch (Decision 0130-3).
pub(crate) const PATCH: WorldDistance = WorldDistance::from_centimetres(50);

/// The patches of surfaces a character has made out, as perception judges what is new: where
/// each is, the sense that made it out, which part of the body met it and what was made out
/// there. Any sense that makes out a surface at a point makes them, touch first (3b.2), and a
/// contact is judged only against its own sense's patches (Decision 0169-5). Kept by the
/// terrain region each lies in, so a contact is judged against the patches near it only
/// (#146). Private to perception; each patch's belief is kept beside its other beliefs.
#[derive(Default)]
pub(crate) struct Patches {
    by_region: BTreeMap<RegionIndex, Vec<Held>>,
}

/// Where a surface was met, by which part, and the sense that made it out.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Contact {
    pub(crate) sense: SenseKind,
    pub(crate) part: ContactPart,
    pub(crate) at: WorldPosition,
}

/// One patch, as perception keeps it.
struct Held {
    sense: SenseKind,
    part: ContactPart,
    at: WorldPosition,
    features: Vec<Feature>,
}

impl Patches {
    /// Whether a contact `sense` made out by `part` at `at`, as `features`, is a new patch, and if
    /// so whether it stands out; `None` if it is a patch already held. Only `sense`'s own patches
    /// count. It is held if the nearest patch the same part met is within a patch's size and made
    /// out the same. A new patch stands out if it was made out differently from the nearest patch
    /// the same part met, or, while that part has met nothing, from the nearest of any part; the
    /// sense's very first stands out.
    /// Only patches nearby count: those in the contact's region and the 26 around it (spec 0130,
    /// 3b.3a settled point 4), so a part whose patches all lie farther off has met nothing near.
    ///
    /// Cost: O(k) in the k patches nearby, for two walks over them, and 27 lookups of
    /// O(log r) in r regions held; no allocation.
    pub(crate) fn judge(&self, contact: Contact, features: &[Feature]) -> Option<bool> {
        let Contact { sense, part, at } = contact;
        let own = self.nearest(at, |held| held.sense == sense && held.part == part);
        if let Some((held, distance)) = own
            && distance <= PATCH
            && held.features == features
        {
            return None;
        }
        let compared = own.or_else(|| self.nearest(at, |held| held.sense == sense));
        Some(compared.is_none_or(|(held, _)| held.features != features))
    }

    /// Holds a new patch.
    pub(crate) fn hold(&mut self, contact: Contact, features: Vec<Feature>) {
        let Contact { sense, part, at } = contact;
        self.by_region
            .entry(RegionIndex::containing(at))
            .or_default()
            .push(Held {
                sense,
                part,
                at,
                features,
            });
    }

    /// The nearest patch to `at` of those `chosen` nearby, and how far it is.
    fn nearest(
        &self,
        at: WorldPosition,
        chosen: impl Fn(&Held) -> bool,
    ) -> Option<(&Held, WorldDistance)> {
        nearby(RegionIndex::containing(at))
            .filter_map(|region| self.by_region.get(&region))
            .flatten()
            .filter(|held| chosen(held))
            .map(|held| (held, held.at.distance_to(at)))
            .min_by(|(_, a), (_, b)| a.metres().total_cmp(&b.metres()))
    }
}

/// `region` and the 26 regions around it, in index order: every patch within a patch's
/// reach of a point in `region`, since a region (4 m) is wider than a patch reaches (`PATCH`,
/// 0.5 m), which `a_patch_never_reaches_past_the_next_region` pins.
pub(crate) fn nearby(region: RegionIndex) -> impl Iterator<Item = RegionIndex> {
    let steps = [-1_i64, 0, 1];
    steps.into_iter().flat_map(move |x| {
        steps.into_iter().flat_map(move |y| {
            steps.into_iter().map(move |z| RegionIndex {
                x: region.x.saturating_add(x),
                y: region.y.saturating_add(y),
                z: region.z.saturating_add(z),
            })
        })
    })
}

#[cfg(test)]
#[path = "patches.tests.rs"]
mod tests;
