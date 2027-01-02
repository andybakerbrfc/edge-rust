//! Helpers for the tests of this crate.

use edge_core::domain::{
    GameEvent, ImageNamespace, ImageReference, LineAppearance, LineId, MapLineFlags, MobjEvent,
    MobjId, Position, SectorAppearance, SectorId, SideAppearance, State, StateGraphic, StateId,
    SubsectorId, SurfaceAppearance, ThingType, ThingTypeId,
};
use edge_playsim::domain::{Line, MobjStore, Sector, SectorProperties, SectorStore};

pub const ORIGIN: Position = Position::new(0.0, 0.0, 0.0);

pub fn thing() -> ThingType {
    let mut thing = ThingType::new("IMP".to_owned(), 3001);
    thing.idle_state = Some(StateId(0));
    thing.radius = 20.0;
    thing.height = 56.0;
    thing
}

pub fn create(mobjs: &mut MobjStore, thing: &ThingType, events: &mut Vec<GameEvent>) -> MobjId {
    mobjs.create(ThingTypeId(0), thing, ORIGIN, SubsectorId(0), SectorId(0), events)
}

pub fn state(tics: i32, next: Option<StateId>) -> State {
    State {
        graphic: StateGraphic::Sprite { name: Some("TROO".to_owned()), frame: 0 },
        bright: 0,
        is_weapon: false,
        tics,
        label: None,
        action: None,
        next,
        jump: None,
    }
}

/// The changes of map objects, without their ids.
#[allow(dead_code)] // not every test file uses it
pub fn mobj_events(events: &[GameEvent]) -> Vec<MobjEvent> {
    let only_mobj = |event: &GameEvent| match event {
        GameEvent::Mobj { event, .. } => Some(event.clone()),
        _ => None,
    };
    events.iter().filter_map(only_mobj).collect()
}

#[allow(dead_code)]
pub fn flat(name: &str) -> ImageReference {
    ImageReference { name: name.to_owned(), namespace: ImageNamespace::Flat }
}

#[allow(dead_code)]
pub fn surface() -> SurfaceAppearance {
    SurfaceAppearance::new(Some(flat("FLAT1")))
}

/// Sectors with these heights of the floor and the ceiling.
#[allow(dead_code)]
pub fn sectors(heights: &[[f32; 2]]) -> SectorStore {
    let sector = |(i, &heights): (usize, &[f32; 2])| {
        let id = SectorId(i);
        let appearance = SectorAppearance::new(id, 7, heights, [surface(), surface()], 160);
        Sector::new(id, appearance, SectorProperties::default())
    };
    SectorStore::new(heights.iter().enumerate().map(sector).collect())
}

/// A line between the sectors 0 and 1.
#[allow(dead_code)]
pub fn line(id: usize) -> Line {
    let side = |sector| {
        Some(SideAppearance {
            top: surface(),
            middle: surface(),
            bottom: surface(),
            sector: SectorId(sector),
            middle_offset: 0.0,
        })
    };
    let appearance = LineAppearance::new(MapLineFlags::NONE, [side(0), side(1)]);
    Line::new(LineId(id), appearance, MapLineFlags::NONE)
}
