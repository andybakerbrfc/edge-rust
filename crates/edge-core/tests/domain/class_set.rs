//! Unit tests for `src/domain/class_set.rs`.

use edge_core::domain::ClassSet;

#[test]
fn a_range_includes_both_ends() {
    let mut classes = ClassSet::EMPTY;
    classes.insert_range(b'B', b'D');
    assert_eq!(classes, ClassSet(0b1110));
    assert!(classes.contains(b'D') && !classes.contains(b'E'));
}

#[test]
fn the_full_set_contains_all_letters() {
    assert!((b'A'..=b'Z').all(|letter| ClassSet::FULL.contains(letter)));
}
