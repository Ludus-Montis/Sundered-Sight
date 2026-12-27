use view::BeliefId;

use super::{Matched, match_by_id};

fn ids<T: Copy>(entries: &[(u64, T)]) -> Vec<(BeliefId, T)> {
    entries
        .iter()
        .map(|&(id, value)| (BeliefId::new(id), value))
        .collect()
}

fn matched(
    before: &[(u64, char)],
    now: &[(u64, &'static str)],
) -> Vec<Matched<char, &'static str>> {
    match_by_id(ids(before).into_iter(), ids(now).into_iter()).collect()
}

fn id(number: u64) -> BeliefId {
    BeliefId::new(number)
}

#[test]
fn nothing_meets_nothing() {
    assert_eq!(matched(&[], &[]), []);
}

#[test]
fn everything_before_is_gone_when_nothing_is_held_now() {
    assert_eq!(
        matched(&[(1, 'a'), (2, 'b')], &[]),
        [Matched::Gone(id(1), 'a'), Matched::Gone(id(2), 'b')]
    );
}

#[test]
fn everything_now_is_new_when_nothing_was_held_before() {
    assert_eq!(
        matched(&[], &[(1, "x"), (2, "y")]),
        [Matched::New(id(1), "x"), Matched::New(id(2), "y")]
    );
}

#[test]
fn an_id_in_both_is_retained_with_both_values() {
    assert_eq!(
        matched(&[(1, 'a')], &[(1, "x")]),
        [Matched::Retained(id(1), 'a', "x")]
    );
}

#[test]
fn interleaved_ids_come_out_in_id_order() {
    assert_eq!(
        matched(
            &[(1, 'a'), (2, 'b'), (4, 'd')],
            &[(2, "y"), (3, "z"), (5, "w")]
        ),
        [
            Matched::Gone(id(1), 'a'),
            Matched::Retained(id(2), 'b', "y"),
            Matched::New(id(3), "z"),
            Matched::Gone(id(4), 'd'),
            Matched::New(id(5), "w"),
        ]
    );
}
