//! The character's own body's pose between ticks (Decision 0184-14): its last two poses, felt by
//! its body sense, blended each frame as positions are (Decision 0095-3), and sent only when it
//! differs from the last sent.

use api::Update;
use form::Pose;
use quantities::progress::Progress;
use view::BeliefId;

/// The own body's poses: the last two ticks', the frame's blend, and the last sent.
#[derive(Default)]
pub(crate) struct Posed {
    /// The belief they pose, and its previous and latest tick's pose.
    held: Option<(BeliefId, Pose, Pose)>,
    /// This frame's blend, kept so a frame allocates nothing but the update's copy.
    blended: Option<Pose>,
    /// What was last sent, to send only a change.
    sent: Option<Pose>,
}

impl Posed {
    /// After a tick: the latest pose becomes the previous, and `now` the latest. A pose of
    /// another belief starts still where it is.
    ///
    /// Cost: a copy of the pose, one small allocation a tick.
    pub(crate) fn record(&mut self, now: Option<(BeliefId, &Pose)>) {
        let Some((id, pose)) = now else {
            self.held = None;
            return;
        };
        self.held = Some(match self.held.take() {
            Some((held, _, latest)) if held == id => (id, latest, pose.clone()),
            _ => (id, pose.clone(), pose.clone()),
        });
    }

    /// The pose to send this frame, `progress` of the way between the ticks' poses, if it
    /// differs from the last sent.
    ///
    /// Cost: each joint blended, into a pose kept for it; a copy for the update when it is sent.
    pub(crate) fn update(&mut self, progress: Progress) -> Option<Update> {
        let (id, previous, latest) = self.held.as_ref()?;
        let blended = self.blended.get_or_insert_with(|| latest.clone());
        // Poses of one belief with different parts, a body changed between ticks, don't
        // blend: the latest is shown as it is.
        if previous
            .towards_into(latest, progress.value(), blended)
            .is_err()
        {
            *blended = latest.clone();
        }
        if self.sent.as_ref() == Some(blended) {
            return None;
        }
        self.sent = Some(blended.clone());
        Some(Update::Pose {
            id: *id,
            pose: blended.clone(),
        })
    }
}

#[cfg(test)]
#[path = "posed.tests.rs"]
mod tests;
