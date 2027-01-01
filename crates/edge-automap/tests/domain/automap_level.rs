//! Unit tests for `src/domain/automap_level.rs`.

use edge_automap::domain::{AutomapColour, AutomapLevel, AutomapOptions};
use edge_bsp::domain::{Point, Seg, SegWall};
use edge_core::domain::{
    Angle, ClassSet, ExtraFloorAppearance, ExtraFloorKind, ExtraFloorStore, GameEvent,
    LineAppearance, LineEvent, LineId, MapLineFlags, MobjAppearance, MobjEvent, MobjId, Plane,
    PlayerAppearance, PlayerEvent, PlayerId, Position, Powerup, RenderFlags, SectorAppearance,
    SectorEvent, SectorId, SubsectorId, SurfaceAppearance, ThingTypeId,
};

const PLAYER: MobjId = MobjId { index: 0, generation: 0 };
const IMP: MobjId = MobjId { index: 1, generation: 0 };

fn object(player: Option<PlayerId>, flags: RenderFlags) -> MobjEvent {
    MobjEvent::Created(MobjAppearance {
        thing_type: ThingTypeId(0),
        position: Position::new(1.0, 2.0, 3.0),
        subsector: SubsectorId(0),
        angle: Angle::ZERO,
        vertical_angle: Angle::ZERO,
        radius: 16.0,
        height: 56.0,
        floor: 0.0,
        ceiling: 128.0,
        state: None,
        tics: 0,
        flags,
        visibility: 1.0,
        player,
        side: ClassSet::EMPTY,
    })
}

fn player(event: PlayerEvent) -> GameEvent {
    GameEvent::Player { id: PlayerId(0), event }
}

fn all_map(amount: f32) -> GameEvent {
    player(PlayerEvent::PowerChanged { powerup: Powerup::AllMap, amount })
}

/// One line between the sectors 0 and 1, a player and a monster.
fn level(flags: MapLineFlags) -> AutomapLevel {
    let sector = |id| {
        let surfaces = [SurfaceAppearance::new(None), SurfaceAppearance::new(None)];
        SectorAppearance::new(SectorId(id), id as i32, [0.0, 128.0], surfaces, 160)
    };
    let mut level = AutomapLevel::default();
    level.apply(&GameEvent::MapLoaded {
        sectors: vec![sector(0), sector(1)],
        lines: vec![LineAppearance::new(flags, [None, None])],
    });
    let body = object(Some(PlayerId(0)), RenderFlags::NONE);
    level.apply(&GameEvent::Mobj { id: PLAYER, event: body });
    let imp = object(None, RenderFlags::MONSTER);
    level.apply(&GameEvent::Mobj { id: IMP, event: imp });
    let mut appearance = PlayerAppearance::new("Player1".to_owned(), false);
    appearance.mobj = Some(PLAYER);
    level.apply(&player(PlayerEvent::Joined(Box::new(appearance))));
    level
}

fn seg(back: Option<usize>) -> Seg {
    Seg {
        start: Point::new(0.0, 0.0),
        end: Point::new(0.0, 64.0),
        angle: Angle::QUARTER,
        length: 64.0,
        partner: None,
        front: SubsectorId(0),
        back: back.map(SubsectorId),
        front_sector: SectorId(0),
        back_sector: back.map(SectorId),
        wall: Some(SegWall { line: LineId(0), side: 0, offset: 0.0 }),
    }
}

fn colour(level: &AutomapLevel, seen: bool, walls: bool) -> Option<AutomapColour> {
    let options = AutomapOptions { walls, ..Default::default() };
    level.line_colour(&seg(Some(1)), seen, &options, PLAYER)
}

fn change(level: &mut AutomapLevel, event: SectorEvent) {
    level.apply(&GameEvent::Sector { id: SectorId(1), event });
}

#[test]
fn only_seen_lines_are_shown() {
    let mut level = level(MapLineFlags::NONE);
    let options = AutomapOptions::default();
    let wall = seg(None);
    assert_eq!(level.line_colour(&wall, true, &options, PLAYER), Some(AutomapColour::Wall));
    assert_eq!(level.line_colour(&wall, false, &options, PLAYER), None);
    level.apply(&all_map(1.0));
    assert_eq!(level.line_colour(&wall, false, &options, PLAYER), Some(AutomapColour::Allmap));
    assert_eq!(level.line_colour(&wall, false, &options, IMP), None);
}

#[test]
fn each_line_is_drawn_once() {
    let level = level(MapLineFlags::NONE);
    let options = AutomapOptions { walls: true, ..Default::default() };
    let mut seg = seg(Some(1));
    seg.wall = Some(SegWall { line: LineId(0), side: 1, offset: 0.0 });
    assert_eq!(level.line_colour(&seg, true, &options, PLAYER), None);
    seg.wall = None;
    assert_eq!(level.line_colour(&seg, true, &options, PLAYER), None);
}

#[test]
fn the_colour_shows_the_difference_between_the_sectors() {
    let mut level = level(MapLineFlags::NONE);
    assert_eq!(colour(&level, true, false), None);
    assert_eq!(colour(&level, true, true), Some(AutomapColour::Allmap));

    let ceiling = Plane::Ceiling;
    change(&mut level, SectorEvent::HeightChanged { plane: ceiling, height: 96.0 });
    assert_eq!(colour(&level, true, false), Some(AutomapColour::Ceiling));
    change(&mut level, SectorEvent::HeightChanged { plane: Plane::Floor, height: 24.0 });
    assert_eq!(colour(&level, true, false), Some(AutomapColour::Step));
    change(&mut level, SectorEvent::HeightChanged { plane: Plane::Floor, height: -25.0 });
    assert_eq!(colour(&level, true, false), Some(AutomapColour::Ledge));
}

#[test]
fn another_extrafloor_is_a_ledge() {
    let mut level = level(MapLineFlags::NONE);
    let mut floors = ExtraFloorStore::none(SectorId(1));
    floors.solid.push(ExtraFloorAppearance {
        line: LineId(0),
        control: SectorId(0),
        kind: ExtraFloorKind::THICK,
        top: 64.0,
        bottom: 32.0,
        properties: SectorId(0),
    });
    change(&mut level, SectorEvent::ExtraFloorsChanged(floors));
    assert_eq!(colour(&level, true, false), Some(AutomapColour::Ledge));
}

#[test]
fn secret_doors_look_like_walls() {
    let mut level = level(MapLineFlags::SECRET);
    assert_eq!(colour(&level, true, false), Some(AutomapColour::Wall));
    assert_eq!(colour(&level, false, true), Some(AutomapColour::Secret));
    let event = LineEvent::FlagsChanged(MapLineFlags::DONT_DRAW);
    level.apply(&GameEvent::Line { id: LineId(0), event });
    assert_eq!(colour(&level, true, false), None);
}

#[test]
fn only_the_cheat_shows_things() {
    let mut level = level(MapLineFlags::NONE);
    let mut options = AutomapOptions::default();
    assert_eq!(level.object_colour(PLAYER, &options), Some(AutomapColour::Player));
    assert_eq!(level.object_colour(IMP, &options), None);
    options.things = true;
    assert_eq!(level.object_colour(IMP, &options), Some(AutomapColour::Monster));
    let event = MobjEvent::FlagsChanged(RenderFlags::MONSTER.and(RenderFlags::DEAD));
    level.apply(&GameEvent::Mobj { id: IMP, event });
    assert_eq!(level.object_colour(IMP, &options), Some(AutomapColour::Corpse));

    // the player has another body now
    level.apply(&player(PlayerEvent::MobjChanged(Some(IMP))));
    assert_eq!(level.object_colour(PLAYER, &options), Some(AutomapColour::Scenery));
    level.apply(&GameEvent::Mobj { id: IMP, event: MobjEvent::Removed });
    assert_eq!(level.object_colour(IMP, &options), None);
}
