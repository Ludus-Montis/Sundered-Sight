use form::Feature;
use observation::ContactPart;
use quantities::spatial::{WorldDistance, WorldPosition};

/// How far a felt patch reaches: a contact by the same part within it, felt the same, is that
/// patch (Decision 0130-3).
pub(crate) const PATCH_METRES: f64 = 0.5;

/// The patches a character has felt, as perception judges what is new: where each is, which
/// part of the body felt it and how it felt. Private to perception; each patch's belief is kept
/// beside its other beliefs.
#[derive(Default)]
pub(crate) struct FeltPatches {
    held: Vec<Held>,
}

/// One felt patch, as perception keeps it.
struct Held {
    part: ContactPart,
    at: WorldPosition,
    felt: Vec<Feature>,
}

impl FeltPatches {
    /// Whether a contact by `part` at `at`, felt as `felt`, is a new patch, and if so whether it
    /// stands out; `None` if it is a patch already held. It is held if the nearest patch the same
    /// part felt is within a patch's size and felt the same. A new patch stands out if it feels
    /// different from the nearest patch the same part felt, or, while that part has felt nothing,
    /// from the nearest of any part; the very first stands out.
    ///
    /// Cost: O(n) in n patches held, for two walks over them; no allocation. A room's patches
    /// are a few hundred at most; past that they are indexed by place (Decision 0130-3).
    pub(crate) fn judge(
        &self,
        part: ContactPart,
        at: WorldPosition,
        felt: &[Feature],
    ) -> Option<bool> {
        let own = self.nearest(at, |held| held.part == part);
        if let Some((held, distance)) = own
            && distance.metres() <= PATCH_METRES
            && held.felt == felt
        {
            return None;
        }
        let compared = own.or_else(|| self.nearest(at, |_| true));
        Some(compared.is_none_or(|(held, _)| held.felt != felt))
    }

    /// Holds a new patch.
    pub(crate) fn hold(&mut self, part: ContactPart, at: WorldPosition, felt: Vec<Feature>) {
        self.held.push(Held { part, at, felt });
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
