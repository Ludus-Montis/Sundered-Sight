//! Spec 0006, 3a.5 R1: a frontend can say why it stopped (`specs/0006-the-split.md`).
//!
//! Written before the implementation.

use api::{Frontend, FrontendError, Session};

#[test]
fn a_frontend_error_says_why() {
    let error = FrontendError::new("no window could be opened");

    assert_eq!(error.reason(), "no window could be opened");
    assert!(
        error.to_string().contains("no window could be opened"),
        "it shows its reason: {error}"
    );
    let _: &dyn std::error::Error = &error;
}

/// A frontend that lets the player quit at once.
struct QuitsAtOnce;

impl Frontend for QuitsAtOnce {
    fn run(self: Box<Self>, _session: Box<dyn Session>) -> Result<(), FrontendError> {
        Ok(())
    }
}

#[test]
fn a_frontend_can_be_held_as_a_trait_object() {
    let held: Box<dyn Frontend> = Box::new(QuitsAtOnce);
    drop(held);
}
