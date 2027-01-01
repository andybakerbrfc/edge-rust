//! Unit tests for `src/domain/extra_floor_store.rs`.

use edge_core::domain::{
    ExtraFloorAppearance, ExtraFloorKind, ExtraFloorStore, LineId, Plane, SectorId,
};

const HOME: SectorId = SectorId(0);

/// An extrafloor whose properties are those of the sector with the same number.
fn extra_floor(number: usize, bottom: f32, top: f32) -> ExtraFloorAppearance {
    ExtraFloorAppearance {
        line: LineId(number),
        control: SectorId(number),
        kind: ExtraFloorKind::PRESENT.and(ExtraFloorKind::THICK),
        top,
        bottom,
        properties: SectorId(number),
    }
}

fn extra_floors() -> ExtraFloorStore {
    ExtraFloorStore {
        solid: vec![extra_floor(1, 32.0, 48.0), extra_floor(2, 96.0, 104.0)],
        liquid: vec![extra_floor(3, 32.0, 64.0), extra_floor(4, 90.0, 100.0)],
        properties: HOME,
    }
}

#[test]
fn both_lists_are_merged_from_the_bottom_to_the_top() {
    let all = extra_floors();
    let order: Vec<usize> = all.upwards().map(|floor| floor.line.0).collect();
    assert_eq!(order, [3, 1, 4, 2]);
}

#[test]
fn the_light_comes_from_the_extrafloor_above() {
    let all = extra_floors();
    let at = |z| all.properties_at(z, 0.0, 128.0).0;
    assert_eq!(at(0.0), 3);
    assert_eq!(at(63.0), 3);
    assert_eq!(at(64.0), 4);
    // the second solid one starts inside the liquid, so it is ignored
    assert_eq!(at(101.0), 0);
    assert_eq!(at(127.0), 0);
}

#[test]
fn extrafloors_outside_of_the_sector_are_ignored() {
    let all = extra_floors();
    assert_eq!(all.properties_at(70.0, 60.0, 80.0), HOME);
}

#[test]
fn the_kind_decides_where_the_surfaces_come_from() {
    let mut floor = extra_floor(5, 0.0, 8.0);
    let control = SectorId(5);
    assert_eq!(floor.top_surface(HOME), (control, Plane::Ceiling));
    assert_eq!(floor.bottom_surface(), (control, Plane::Floor));

    floor.kind = ExtraFloorKind::PRESENT;
    assert_eq!(floor.top_surface(HOME), (control, Plane::Floor));
    assert_eq!(floor.bottom_surface(), (control, Plane::Floor));

    floor.kind = ExtraFloorKind::PRESENT.and(ExtraFloorKind::BOOM_TEXTURE);
    assert_eq!(floor.top_surface(HOME), (HOME, Plane::Floor));
    assert_eq!(floor.bottom_surface(), (control, Plane::Ceiling));
}
