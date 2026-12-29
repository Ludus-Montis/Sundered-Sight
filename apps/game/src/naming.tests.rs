use super::*;

#[test]
fn a_pack_name_is_lower_case_letters_digits_and_underscores() {
    for name in ["sundered_sight", "stone", "pack_2", "_"] {
        assert!(is_pack_name(name), "{name:?}");
    }
    for name in [
        "",
        "Stone",
        "stone pack",
        "stone::pack",
        "stone-pack",
        "café",
    ] {
        assert!(!is_pack_name(name), "{name:?}");
    }
}

#[test]
fn an_entrys_own_label_is_qualified_by_its_pack() {
    assert_eq!(own("stone", "chalk").as_deref(), Some("stone::chalk"));
    assert_eq!(
        own("stone", "grey-stone").as_deref(),
        Some("stone::grey-stone")
    );
    assert_eq!(
        own("stone", "other::chalk"),
        None,
        "a separator is a reference's"
    );
    assert_eq!(own("stone", ""), None, "empty");
}

#[test]
fn a_bare_reference_is_the_packs_own_and_a_full_one_is_kept() {
    assert_eq!(reference("stone", "chalk").as_deref(), Some("stone::chalk"));
    assert_eq!(
        reference("stone", "marble_pack::marble").as_deref(),
        Some("marble_pack::marble")
    );
}

#[test]
fn a_reference_that_names_nothing_is_refused() {
    for written in ["", "::chalk", "stone::", "Stone::chalk", "a::b::c"] {
        assert_eq!(reference("stone", written), None, "{written:?}");
    }
}

#[test]
fn a_full_label_names_its_pack() {
    assert_eq!(pack_of("marble_pack::marble"), Some("marble_pack"));
    assert_eq!(pack_of("chalk"), None);
}
