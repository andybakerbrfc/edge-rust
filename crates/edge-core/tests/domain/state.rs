//! Unit tests for `src/domain/state.rs`.

use edge_core::domain::{StateGroup, StateId};

fn group() -> StateGroup {
    StateGroup { ranges: vec![(StateId(2), StateId(4)), (StateId(8), StateId(9))] }
}

#[test]
fn the_newest_label_is_found() {
    let labels = [(2, "A"), (4, "B"), (8, "A"), (6, "C")];
    let has_label = |id: StateId, label: &str| labels.contains(&(id.0, label));
    assert_eq!(group().find_label("A", has_label), Some(StateId(8)));
    assert_eq!(group().find_label("B", has_label), Some(StateId(4)));
    // State 6 is in neither range.
    assert_eq!(group().find_label("C", has_label), None);
}

#[test]
fn a_group_contains_the_states_of_its_ranges() {
    let found: Vec<usize> = (0..12).filter(|&i| group().contains(StateId(i))).collect();
    assert_eq!(found, [2, 3, 4, 8, 9]);
}
