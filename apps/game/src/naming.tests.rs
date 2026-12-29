use super::*;

#[test]
fn a_name_is_lower_case_words_joined_by_single_underscores() {
    for name in ["sundered_sight", "stone", "light_stone", "pack_2", "a2_b3"] {
        assert!(is_name(name), "{name:?}");
    }
}

#[test]
fn anything_else_is_not_a_name() {
    let not_names = [
        "",
        "_",
        "_stone",
        "stone_",
        "light__stone",
        "light-stone",
        "Stone",
        "2pack",
        "stone pack",
        "stone:pack",
        "café",
    ];
    for name in not_names {
        assert!(!is_name(name), "{name:?}");
    }
}

#[test]
fn an_entrys_own_label_is_qualified_by_its_pack() {
    assert_eq!(own("stone", "chalk").as_deref(), Some("stone:chalk"));
    assert_eq!(
        own("stone", "grey_stone").as_deref(),
        Some("stone:grey_stone")
    );
    assert_eq!(
        own("stone", "other:chalk"),
        None,
        "a separator is a reference's"
    );
    assert_eq!(own("stone", "grey-stone"), None, "not a name");
}

#[test]
fn a_bare_reference_is_the_packs_own_and_a_full_one_is_kept() {
    assert_eq!(reference("stone", "chalk").as_deref(), Some("stone:chalk"));
    assert_eq!(
        reference("stone", "marble_pack:marble").as_deref(),
        Some("marble_pack:marble")
    );
}

#[test]
fn a_reference_that_names_nothing_is_refused() {
    for written in [
        "",
        ":chalk",
        "stone:",
        "Stone:chalk",
        "a:b:c",
        "stone::chalk",
    ] {
        assert_eq!(reference("stone", written), None, "{written:?}");
    }
}

#[test]
fn a_full_label_names_its_pack() {
    assert_eq!(pack_of("marble_pack:marble"), Some("marble_pack"));
    assert_eq!(pack_of("chalk"), None);
}
