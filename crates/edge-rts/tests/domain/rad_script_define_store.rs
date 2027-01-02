//! Unit tests for `src/domain/rad_script_define_store.rs`.

use edge_rts::domain::RadScriptDefineStore;

#[test]
fn the_newest_value_counts() {
    let mut defines = RadScriptDefineStore::default();
    assert_eq!(defines.find("A"), None);
    defines.add("A".to_owned(), "1".to_owned());
    defines.add("a".to_owned(), "2".to_owned());
    assert_eq!(defines.find("A"), Some("2"));
}
