//! Unit tests for `src/domain/automap_options.rs`.

use edge_automap::domain::AutomapOptions;

#[test]
fn scripts_see_the_options_as_a_number() {
    let options = AutomapOptions { grid: true, things: true, ..AutomapOptions::default() };
    assert_eq!(options.bits(), 1 + 8 + 16);
    assert_eq!(AutomapOptions::from_bits(1 + 8 + 16), options);
}

#[test]
fn scripts_can_set_all_map_but_not_read_it() {
    let options = AutomapOptions::from_bits(2);
    assert!(options.all_map);
    assert_eq!(options.bits(), 0);
}
