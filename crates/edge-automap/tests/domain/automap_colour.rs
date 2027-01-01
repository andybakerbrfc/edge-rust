//! Unit tests for `src/domain/automap_colour.rs`.

use edge_automap::domain::{AutomapColour, AutomapColourStore};
use edge_core::domain::Colour;

#[test]
fn scripts_can_change_a_colour() {
    let mut colours = AutomapColourStore::default();
    assert_eq!(colours.get(AutomapColour::Scenery), Colour::new(120, 60, 30));
    colours.set(AutomapColour::Wall, Colour::WHITE);
    assert_eq!(colours.get(AutomapColour::Wall), Colour::WHITE);
    assert_eq!(colours.get(AutomapColour::Step), Colour::new(192, 128, 80));
}
