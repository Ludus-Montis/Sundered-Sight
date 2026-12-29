use super::*;

#[test]
fn a_sample_without_a_material_costs_no_more_than_one_with() {
    assert_eq!(size_of::<Option<MaterialId>>(), 2);
    assert_eq!(size_of::<Option<AppearanceId>>(), 2);
}

#[test]
fn numbers_start_at_one_and_map_back_to_their_index() {
    for i in [0, 1, 65_534] {
        let n = number(i).expect("within range");
        assert_eq!(usize::from(n.get()), i + 1);
        assert_eq!(index(n), i);
    }
    assert_eq!(number(65_535), None, "past the last number");
}
