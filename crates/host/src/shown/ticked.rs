use view::BeliefLocation;

// One belief's location at the previous tick and the latest.
pub(super) struct Ticked {
    previous: BeliefLocation,
    latest: BeliefLocation,
}
