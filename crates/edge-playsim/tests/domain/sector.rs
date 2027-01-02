//! Unit tests for `src/domain/sector.rs`.

use edge_core::domain::{
    GameEvent, Plane, Position, SectorEvent, SectorId, SoundEvent, SoundFlags, SoundId, SoundSource,
    SurfaceEvent,
};

use crate::common::sectors;

#[test]
fn a_change_without_a_difference_creates_no_event() {
    let mut sectors = sectors(&[[0.0, 128.0]]);
    let sector = &mut sectors[SectorId(0)];
    let mut events = Vec::new();
    sector.set_light(160, &mut events);
    sector.set_colourmap(None, &mut events);
    sector.set_height(Plane::Ceiling, 128.0, &mut events);
    sector.scroll(&mut events);
    assert_eq!(events, []);

    sector.set_light(200, &mut events);
    assert_eq!(
        events,
        [GameEvent::Sector { id: SectorId(0), event: SectorEvent::LightChanged(200) }]
    );
    assert_eq!(sector.appearance().light, 200);
}

#[test]
fn only_surfaces_with_a_speed_are_scrolled() {
    let mut sectors = sectors(&[[0.0, 128.0]]);
    let sector = &mut sectors[SectorId(0)];
    sector.ceiling_scroll = [-1.0, 4095.0];
    let mut events = Vec::new();
    sector.scroll(&mut events);
    sector.scroll(&mut events);
    let scrolled = |offset| GameEvent::Sector {
        id: SectorId(0),
        event: SectorEvent::SurfaceChanged {
            plane: Plane::Ceiling,
            change: SurfaceEvent::OffsetChanged(offset),
        },
    };
    assert_eq!(events, [scrolled([-1.0, 4095.0]), scrolled([-2.0, 4094.0])]);
}

#[test]
fn sounds_come_from_the_origin_of_the_sector() {
    let mut sectors = sectors(&[[0.0, 128.0]]);
    let sector = &mut sectors[SectorId(0)];
    sector.sound_origin = Position::new(1.0, 2.0, 3.0);
    let mut events = Vec::new();
    sector.start_sound(SoundId(3), SoundFlags::NONE, &mut events);
    sector.stop_sounds(&mut events);
    let source = SoundSource::Sector(SectorId(0));
    let GameEvent::Sound(SoundEvent::Started(start)) = &events[0] else { panic!() };
    assert_eq!((start.source, start.position), (source, Some(sector.sound_origin)));
    assert_eq!(events[1], GameEvent::Sound(SoundEvent::Stopped(source)));
}
