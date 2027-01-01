//! Unit tests for `src/domain/map.rs`.

use edge_core::domain::GameEvent;
use edge_playsim::domain::Map;

use crate::common::{line, sectors};

#[test]
fn the_first_event_contains_the_whole_level() {
    let map = Map { sectors: sectors(&[[0.0, 128.0], [8.0, 64.0]]), lines: vec![line(0)] };
    let GameEvent::MapLoaded { sectors, lines } = map.loaded() else { panic!() };
    assert_eq!(sectors.iter().map(|sector| sector.floor_height).collect::<Vec<_>>(), [0.0, 8.0]);
    assert_eq!(lines, [map.lines[0].appearance().clone()]);
}
