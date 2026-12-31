//! Decision 0169-7: a look's values are laid out as the shader reads them, and held once.

use form::Property;

use super::*;

/// The shader, as the binary embeds it.
const SHADER: &str = include_str!("shaders/surface_pattern.wesl");

/// The field names of the shader's `LookValues`, in order.
fn shader_fields() -> Vec<&'static str> {
    let body = SHADER
        .split("struct LookValues {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .expect("the shader declares LookValues");
    body.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .filter_map(|line| line.split(':').next())
        .map(str::trim)
        .collect()
}

#[test]
fn the_shader_reads_each_property_from_its_slot() {
    let mut placed = Property::ALL.to_vec();
    placed.sort_by_key(|&property| slot(property));
    let names = placed
        .iter()
        .map(|property| format!("{property:?}").to_lowercase())
        .collect::<Vec<_>>();

    assert_eq!(shader_fields(), names);
    assert_eq!(
        placed.len(),
        size_of::<Values>() / size_of::<f32>(),
        "a slot each"
    );
}

#[test]
fn the_first_look_is_nothing_shown() {
    let mut looks = LookValues::default();

    assert_eq!(looks.values(), &[[UNKNOWN; 4]]);
    assert_eq!(looks.index_of(&[]), 0, "a look of nothing is the first");
}

#[test]
fn new_values_are_held_in_turn() {
    let mut looks = LookValues::default();

    assert_eq!(looks.index_for([0.1, 0.2, 0.3, 0.4]), 1);
    assert_eq!(looks.index_for([0.4, 0.3, 0.2, 0.1]), 2);
    assert_eq!(looks.index_for([0.1, 0.2, 0.3, 0.4]), 1, "held once");
    assert_eq!(looks.values().len(), 3);
}
