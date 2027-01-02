//! Unit tests for `src/domain/sector_store.rs`.

use edge_core::domain::{ExtraFloorKind, LineId, Plane, SectorId};
use edge_playsim::domain::{ExtraFloorFit, SectorStore};

use crate::common::sectors;

const ROOM: SectorId = SectorId(0);
const THICK: ExtraFloorKind = ExtraFloorKind::PRESENT.and(ExtraFloorKind::THICK);
const WATER: ExtraFloorKind = THICK.and(ExtraFloorKind::LIQUID).and(ExtraFloorKind::FLOODER);

/// Adds an extrafloor for each of the other sectors, which has the same number as its
/// line.
fn with_floors(heights: &[[f32; 2]], kinds: &[ExtraFloorKind]) -> SectorStore {
    let mut sectors = sectors(heights);
    for (i, &kind) in kinds.iter().enumerate() {
        let (line, control) = (LineId(i + 1), SectorId(i + 1));
        sectors.add_extra_floor(ROOM, line, control, kind, &mut Vec::new()).unwrap();
    }
    sectors.flood_extra_floors(ROOM, &mut Vec::new());
    sectors
}

fn solid_lines(sectors: &SectorStore) -> Vec<usize> {
    sectors[ROOM].appearance().extra_floors.solid.iter().map(|floor| floor.line.0).collect()
}

#[test]
fn extrafloors_are_sorted_by_their_height() {
    let heights = [[0.0, 128.0], [64.0, 72.0], [16.0, 24.0], [96.0, 100.0]];
    let sectors = with_floors(&heights, &[THICK, THICK, THICK]);
    assert_eq!(solid_lines(&sectors), [2, 1, 3]);
}

#[test]
fn an_extrafloor_must_fit() {
    let heights = [[0.0, 128.0], [64.0, 72.0], [96.0, 100.0]];
    let mut sectors = with_floors(&heights, &[THICK, THICK]);
    let fit = |sectors: &SectorStore, bottom, top| sectors.extra_floor_fits(ROOM, bottom, top);
    assert_eq!(fit(&sectors, 0.0, 64.0), Ok(()));
    assert_eq!(fit(&sectors, 0.0, 129.0), Err(ExtraFloorFit::StuckInCeiling));
    assert_eq!(fit(&sectors, -1.0, 8.0), Err(ExtraFloorFit::StuckInFloor));
    assert_eq!(fit(&sectors, 60.0, 68.0), Err(ExtraFloorFit::StuckInExtraFloor));
    // number 24 in docs/observed-bugs.md
    assert_eq!(fit(&sectors, 90.0, 99.0), Ok(()));

    let mut events = Vec::new();
    sectors[SectorId(1)].set_height(Plane::Floor, 120.0, &mut events);
    sectors[SectorId(1)].set_height(Plane::Ceiling, 140.0, &mut events);
    let control = SectorId(1);
    let error = sectors.add_extra_floor(ROOM, LineId(9), control, THICK, &mut events).unwrap_err();
    assert_eq!(
        error.to_string(),
        "Extrafloor with z range of 120 / 140 is stuck in sector #0's ceiling."
    );
}

#[test]
fn an_extrafloor_moves_with_its_control_sector() {
    let mut sectors = with_floors(&[[0.0, 128.0], [64.0, 72.0]], &[THICK]);
    let control = SectorId(1);
    let heights = |sectors: &SectorStore| {
        let floor = sectors[ROOM].appearance().extra_floors.solid[0];
        (floor.bottom, floor.top)
    };
    let mut events = Vec::new();
    sectors.move_plane(control, Plane::Ceiling, 8.0, &mut events);
    assert_eq!(heights(&sectors), (64.0, 72.0));
    assert_eq!(sectors.move_controlled_floors(control, &mut events), [ROOM]);
    assert_eq!(heights(&sectors), (64.0, 80.0));
    assert_eq!(events.len(), 2);
}

#[test]
fn water_changes_everything_below() {
    let heights = [[0.0, 128.0], [32.0, 40.0], [40.0, 64.0]];
    let sectors = with_floors(&heights, &[THICK, WATER]);
    let all = &sectors[ROOM].appearance().extra_floors;
    assert_eq!(all.solid[0].properties, SectorId(2));
    assert_eq!(all.liquid[0].properties, SectorId(2));
    assert_eq!(all.properties, ROOM);
}

#[test]
fn a_room_full_of_water_has_the_light_of_the_water() {
    let mut sectors = with_floors(&[[0.0, 128.0], [100.0, 164.0]], &[WATER]);
    assert_eq!(sectors[ROOM].appearance().extra_floors.properties, ROOM);
    sectors.move_plane(ROOM, Plane::Ceiling, -28.0, &mut Vec::new());
    assert_eq!(sectors[ROOM].appearance().extra_floors.properties, SectorId(1));
}

#[test]
fn sectors_are_found_by_their_tag() {
    let sectors = sectors(&[[0.0, 1.0], [0.0, 1.0]]);
    assert_eq!(sectors.with_tag(7).collect::<Vec<_>>(), [SectorId(0), SectorId(1)]);
    assert_eq!(sectors.with_tag(8).count(), 0);
}
