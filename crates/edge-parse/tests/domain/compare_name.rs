//! Unit tests for `src/domain/compare_name.rs`.

use edge_parse::domain::same_name;

#[test]
fn case_spaces_and_underscores_do_not_matter() {
    assert!(same_name("RADIUS_TRIGGER", "RadiusTrigger"));
    assert!(same_name(" a _b", "AB_"));
    assert!(same_name("", "_"));
}

#[test]
fn other_differences_matter() {
    assert!(!same_name("IMP", "IMPS"));
    assert!(!same_name("IMP-1", "IMP1"));
}
