//! Spec 0006, 3a.5 R1: a frontend can say why it stopped (`specs/0006-the-split.md`).
//!
//! Written before the implementation.

use std::error::Error;

use api::{Frontend, FrontendError, Session};

/// A frontend's own error, as a client would have it.
#[derive(Debug)]
struct NoWindow;

impl std::fmt::Display for NoWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "no window could be opened")
    }
}

impl std::error::Error for NoWindow {}

#[test]
fn a_frontend_error_keeps_the_frontends_own_error() {
    let error = FrontendError::new(NoWindow);

    let source = error
        .source()
        .expect("the frontend's error is kept as the source");
    assert!(
        source.downcast_ref::<NoWindow>().is_some(),
        "as itself: {source:?}"
    );
    assert!(
        error.to_string().contains("no window could be opened"),
        "and shown: {error}"
    );
}

#[test]
fn a_frontend_error_can_be_just_a_message() {
    let error = FrontendError::new("the window was closed by the system");

    assert!(
        error
            .to_string()
            .contains("the window was closed by the system")
    );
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
