//! Unit tests for `src/domain/rmap.rs`.

use edge_core::domain::{
    GameEvent, ImageNamespace, ImageReference, LineAppearance, LineEvent, LineId, MapLineFlags,
    Plane, SectorAppearance, SectorEvent, SectorId, SideAppearance, SurfaceAppearance, SurfaceEvent,
};
use edge_renderer::domain::Rmap;

fn flat(name: &str) -> ImageReference {
    ImageReference { name: name.to_owned(), namespace: ImageNamespace::Flat }
}

fn sector(id: usize, heights: [f32; 2], ceiling: &str) -> SectorAppearance {
    let surfaces = [flat("FLAT1"), flat(ceiling)].map(|image| SurfaceAppearance::new(Some(image)));
    SectorAppearance::new(SectorId(id), 0, heights, surfaces, 160)
}

fn line(front: usize, back: usize, flags: MapLineFlags) -> LineAppearance {
    let surface = SurfaceAppearance::new(None);
    let side = |sector| {
        Some(SideAppearance {
            top: surface.clone(),
            middle: surface.clone(),
            bottom: surface.clone(),
            sector: SectorId(sector),
            middle_offset: 0.0,
        })
    };
    LineAppearance::new(flags, [side(front), side(back)])
}

/// Sector 2 is inside, and connects the two parts of the sky.
fn map() -> Rmap {
    let mut map = Rmap::new(flat("F_SKY1"));
    map.apply(&GameEvent::MapLoaded {
        sectors: vec![
            sector(0, [0.0, 128.0], "F_SKY1"),
            sector(1, [0.0, 400.0], "F_SKY1"),
            sector(2, [0.0, 64.0], "CEIL1"),
            sector(3, [0.0, 600.0], "F_SKY1"),
        ],
        lines: vec![
            line(0, 1, MapLineFlags::MAPPED),
            line(1, 2, MapLineFlags::NONE),
            line(2, 3, MapLineFlags::NONE),
        ],
    });
    map
}

fn sky_heights(map: &Rmap) -> Vec<Option<f32>> {
    map.sectors().iter().map(|sector| sector.sky_height).collect()
}

#[test]
fn connected_sectors_have_the_same_sky() {
    assert_eq!(sky_heights(&map()), [Some(400.0), Some(400.0), None, Some(600.0)]);
}

#[test]
fn a_new_sky_connects_others() {
    let mut map = map();
    let change = |image| SectorEvent::SurfaceChanged {
        plane: Plane::Ceiling,
        change: SurfaceEvent::ImageChanged(Some(flat(image))),
    };
    map.apply(&GameEvent::Sector { id: SectorId(2), event: change("CEIL2") });
    assert_eq!(sky_heights(&map)[2], None);
    map.apply(&GameEvent::Sector { id: SectorId(2), event: change("F_SKY1") });
    assert_eq!(sky_heights(&map), [Some(600.0); 4]);
}

#[test]
fn a_new_level_replaces_the_last_one() {
    let mut map = map();
    map.mark_mapped(LineId(1));
    let mapped = |map: &Rmap| map.lines().iter().map(|line| line.mapped).collect::<Vec<_>>();
    assert_eq!(mapped(&map), [true, true, false]);
    map.apply(&GameEvent::MapLoaded {
        sectors: vec![sector(0, [0.0, 8.0], "CEIL1")],
        lines: vec![line(0, 0, MapLineFlags::NONE)],
    });
    assert_eq!(sky_heights(&map), [None]);
    assert_eq!(mapped(&map), [false]);
}

#[test]
fn changes_are_followed() {
    let mut map = map();
    map.apply(&GameEvent::Sector { id: SectorId(1), event: SectorEvent::LightChanged(90) });
    map.apply(&GameEvent::Line { id: LineId(2), event: LineEvent::Opened(8.0) });
    assert_eq!(map.sector(SectorId(1)).appearance.light, 90);
    assert_eq!(map.properties_at(SectorId(1), 0.0).light, 90);
    assert_eq!(map.line(LineId(2)).appearance.opening, 8.0);
}
