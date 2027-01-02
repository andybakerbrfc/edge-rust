//! Unit tests for `src/domain/rworld.rs`.

use edge_core::domain::{
    Angle, ClassSet, GameEvent, ImageNamespace, ImageReference, LineAppearance, LineId,
    MapLineFlags, MobjAppearance, MobjEvent, MobjId, PlayerAppearance, PlayerEvent, PlayerId,
    Position, RenderFlags, SubsectorId, ThingTypeId,
};
use edge_renderer::domain::{RendererState, RendererStateError, Rworld};

const IMP: MobjId = MobjId { index: 0, generation: 0 };

fn mobj(event: MobjEvent) -> GameEvent {
    GameEvent::Mobj { id: IMP, event }
}

fn player(event: PlayerEvent) -> GameEvent {
    GameEvent::Player { id: PlayerId(0), event }
}

/// What the simulation sends after loading.
fn loaded() -> Rworld {
    let sky = ImageReference { name: "F_SKY1".to_owned(), namespace: ImageNamespace::Flat };
    let mut world = Rworld::new(sky);
    let line = || LineAppearance::new(MapLineFlags::NONE, [None, None]);
    let mut appearance = PlayerAppearance::new("Player1".to_owned(), false);
    appearance.ready_weapon = Some(2);
    let events = [
        GameEvent::MapLoaded { sectors: Vec::new(), lines: vec![line(), line()] },
        mobj(MobjEvent::Created(MobjAppearance {
            thing_type: ThingTypeId(0),
            position: Position::default(),
            subsector: SubsectorId(0),
            angle: Angle::ZERO,
            vertical_angle: Angle::ZERO,
            radius: 20.0,
            height: 56.0,
            floor: 0.0,
            ceiling: 128.0,
            state: None,
            tics: 0,
            flags: RenderFlags::NONE,
            visibility: 1.0,
            player: None,
            side: ClassSet::EMPTY,
        })),
        player(PlayerEvent::Joined(Box::new(appearance))),
    ];
    for event in events {
        world.apply(&event, &[]);
    }
    world
}

#[test]
fn the_state_can_be_read_and_written() {
    let mut world = loaded();
    world.map.mark_mapped(LineId(1));
    for event in [
        mobj(MobjEvent::SkinChanged(3)),
        mobj(MobjEvent::LightSet(64.0)),
        mobj(MobjEvent::LightFaded(32.0)),
        player(PlayerEvent::WeaponSkinChanged { slot: 2, skin: 5 }),
    ] {
        world.apply(&event, &[]);
    }
    let state = world.state();

    let mut after = loaded();
    assert_eq!(after.players.get(PlayerId(0)).unwrap().weapon_skin(), 1);
    after.restore(&state).unwrap();
    assert_eq!(after, world);
    assert_eq!(after.state(), state);
    assert_eq!(after.players.get(PlayerId(0)).unwrap().weapon_skin(), 5);
}

#[test]
fn movements_are_over_after_loading() {
    let mut world = loaded();
    let state = world.state();
    let event = MobjEvent::MovedSmoothly { from: Position::default(), tics: 4 };
    world.apply(&mobj(event), &[]);
    world.restore(&state).unwrap();
    assert_eq!(world.robjs.get(IMP).unwrap().interpolation, None);
}

#[test]
fn a_state_must_belong_to_the_level() {
    let mut world = loaded();
    world.map.mark_mapped(LineId(0));
    let before = world.clone();
    let mut error = |change: fn(&mut RendererState)| {
        let mut state = loaded().state();
        change(&mut state);
        let error = world.restore(&state).unwrap_err();
        assert_eq!(world, before, "nothing changes");
        error
    };
    let other = MobjId { index: 0, generation: 1 };
    let unknown = error(|state| {
        let imp = state.robjs[&IMP].clone();
        state.robjs.insert(MobjId { index: 0, generation: 1 }, imp);
    });
    assert_eq!(unknown, RendererStateError::UnknownObject(other));
    assert_eq!(error(|state| state.robjs.clear()), RendererStateError::MissingObject(IMP));
    let player = error(|state| state.weapon_skins.extend([(PlayerId(7), Default::default())]));
    assert_eq!(player, RendererStateError::UnknownPlayer(PlayerId(7)));
    let line = error(|state| state.seen_lines.extend([LineId(2)]));
    assert_eq!(line, RendererStateError::UnknownLine(LineId(2)));
    let skin = error(|state| state.robjs.get_mut(&IMP).unwrap().model_skin = 10);
    assert_eq!(skin, RendererStateError::InvalidSkin(10));
}

#[test]
fn players_can_be_missing_after_returning_to_a_level() {
    let mut world = loaded();
    world.apply(&player(PlayerEvent::WeaponSkinChanged { slot: 2, skin: 5 }), &[]);
    let mut state = world.state();
    state.weapon_skins.clear();
    world.restore(&state).unwrap();
    assert_eq!(world.players.get(PlayerId(0)).unwrap().weapon_skin(), 5);
}
