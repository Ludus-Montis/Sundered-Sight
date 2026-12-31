//! Spec 0130, 3b.3b R18: ranges, and the kinds a character knows at the start
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-5).
//!
//! Written before the implementation. A range is a stretch of a property's scale, as
//! fractions from 0 to 1. Knowledge links kinds by label, which it doesn't keep.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use form::Property;
use perception::{Knowledge, KnowledgeError, Range, TaughtKind};

fn kind(label: &str, kind_of: Option<&str>) -> TaughtKind {
    TaughtKind {
        label: label.to_owned(),
        name: label.to_owned(),
        kind_of: kind_of.map(str::to_owned),
        ranges: vec![(
            Property::Hardness,
            Range::new(0.5, 1.0).expect("test range rises within the scale"),
        )],
        by_sense: Vec::new(),
    }
}

/// A kind with kinds under it: it spans theirs, so it states no range (Decision 0169-4).
fn category(label: &str) -> TaughtKind {
    TaughtKind {
        ranges: Vec::new(),
        ..kind(label, None)
    }
}

#[test]
fn a_range_rises_within_the_scale() {
    let range = Range::new(0.0, 1.0).expect("the whole scale is a range");
    assert_eq!((range.from(), range.to()), (0.0, 1.0));
    let range = Range::new(0.25, 0.5).expect("a stretch of it is a range");
    assert_eq!((range.from(), range.to()), (0.25, 0.5));

    for (from, to) in [
        (0.5, 0.5),
        (0.75, 0.5),
        (-0.1, 0.5),
        (0.5, 1.1),
        (f64::NAN, 0.5),
        (0.0, f64::INFINITY),
    ] {
        assert_eq!(Range::new(from, to), None, "{from} to {to} is no range");
    }
}

#[test]
fn knowledge_refuses_what_cannot_be_known() {
    let refused = |kinds| match Knowledge::new(kinds) {
        Ok(_) => panic!("expected the kinds to be refused"),
        Err(error) => error,
    };

    assert!(
        Knowledge::new(vec![category("rock"), kind("stone", Some("rock"))]).is_ok(),
        "a kind of a broader kind, in either order"
    );
    assert!(Knowledge::new(vec![kind("stone", Some("rock")), category("rock")]).is_ok());

    assert_eq!(
        refused(vec![kind("rock", None), kind("rock", None)]),
        KnowledgeError::DuplicateLabel("rock".to_owned())
    );
    assert_eq!(
        refused(vec![kind("stone", Some("rock"))]),
        KnowledgeError::UnknownBroader {
            kind: "stone".to_owned(),
            broader: "rock".to_owned(),
        }
    );
    assert!(matches!(
        refused(vec![kind("rock", Some("rock"))]),
        KnowledgeError::Cycle(_)
    ));
    assert!(matches!(
        refused(vec![
            kind("a", Some("b")),
            kind("b", Some("c")),
            kind("c", Some("a")),
        ]),
        KnowledgeError::Cycle(_)
    ));
    assert!(!KnowledgeError::Cycle("a".to_owned()).to_string().is_empty());
}
