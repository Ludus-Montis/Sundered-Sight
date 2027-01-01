use crate::Role;

/// Why parts can't be a body plan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlanError {
    /// It has no parts.
    Empty,
    /// The first part hangs from another: the root must come first.
    RootNotFirst,
    /// This part hangs from one the plan hasn't.
    UnknownParent(Role),
    /// This part hangs from one that comes after it.
    ParentAfterChild(Role),
    /// Two parts have this role.
    RoleTwice(Role),
    /// Its parts' and elements' mass shares sum to `total`, not the whole body.
    MassDoesntAddUp {
        /// What they sum to.
        total: f64,
    },
    /// This joint is limited by flesh, but its part or its parent has none.
    NoFleshAt(Role),
    /// This part's `along` or `bends_about` isn't a direction.
    NotADirection(Role),
}
