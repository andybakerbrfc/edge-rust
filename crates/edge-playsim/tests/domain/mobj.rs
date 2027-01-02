//! Unit tests for `src/domain/mobj.rs`.

use edge_core::domain::{
    Angle, Colour, DynamicLightKind, ExtendedFlags, GameEvent, MobjEvent, MobjId, PlayerId,
    Position, RenderFlags, SectorId, SoundEvent, SoundFlags, SoundId, SoundRole, SoundSource,
    StateId, SubsectorId, ThingFlags, ThingTypeId,
};
use edge_playsim::domain::{Mobj, MobjStore};

use crate::common::{ORIGIN, create, mobj_events, state, thing};

/// Calls `change` for a new object, and returns the events of this change.
fn events_of(change: impl FnOnce(&mut Mobj, &mut Vec<GameEvent>)) -> Vec<MobjEvent> {
    let (mut mobjs, mut events) = (MobjStore::default(), Vec::new());
    let id = create(&mut mobjs, &thing(), &mut events);
    events.clear();
    change(mobjs.get_mut(id).unwrap(), &mut events);
    mobj_events(&events)
}

fn with_new_mobj(check: impl FnOnce(&mut Mobj, &mut Vec<GameEvent>)) {
    events_of(check);
}

#[test]
fn the_first_state_is_entered_when_the_object_thinks() {
    let (mut mobjs, mut events) = (MobjStore::default(), Vec::new());
    let mut definition = thing();
    definition.meander_state = Some(StateId(7));
    let id = create(&mut mobjs, &definition, &mut events);
    let mobj = mobjs.get(id).unwrap();
    assert_eq!((mobj.state(), mobj.next_state), (Some(StateId(7)), Some(StateId(7))));
    assert_eq!(mobj.tics(), 0);
}

#[test]
fn usable_things_react_to_being_touched() {
    let (mut mobjs, mut events) = (MobjStore::default(), Vec::new());
    let mut definition = thing();
    definition.extended_flags = ExtendedFlags::USABLE;
    let id = create(&mut mobjs, &definition, &mut events);
    assert!(mobjs.get(id).unwrap().flags().contains(ThingFlags::TOUCHY));
}

#[test]
fn changes_which_can_be_seen_are_reported() {
    let position = Position::new(1.0, 2.0, 3.0);
    let subsector = SubsectorId(4);
    assert_eq!(
        events_of(|mobj, events| mobj.place(position, subsector, SectorId(5), events)),
        [MobjEvent::Moved { position, subsector }]
    );
    assert_eq!(events_of(|mobj, events| mobj.set_z(8.0, events)), [MobjEvent::ZChanged(8.0)]);
    assert_eq!(
        events_of(|mobj, events| mobj.set_angle(Angle::HALF, events)),
        [MobjEvent::Turned { angle: Angle::HALF, vertical_angle: Angle::ZERO }]
    );
    assert_eq!(
        events_of(|mobj, events| mobj.set_size(20.0, 14.0, events)),
        [MobjEvent::SizeChanged { radius: 20.0, height: 14.0 }]
    );
    assert_eq!(
        events_of(|mobj, events| mobj.set_space(-8.0, 128.0, events)),
        [MobjEvent::SpaceChanged { floor: -8.0, ceiling: 128.0 }]
    );
    assert_eq!(
        events_of(|mobj, events| mobj.set_player(Some(PlayerId(1)), events)),
        [MobjEvent::PlayerChanged(Some(PlayerId(1)))]
    );
}

#[test]
fn setting_the_same_value_is_not_a_change() {
    let events = events_of(|mobj, events| {
        mobj.set_z(0.0, events);
        mobj.set_angle(Angle::ZERO, events);
        mobj.set_vertical_angle(Angle::ZERO, events);
        mobj.set_size(20.0, 56.0, events);
        mobj.set_space(0.0, 0.0, events);
        mobj.set_tics(0, events);
        mobj.set_visibility(1.0, events);
        mobj.set_player(None, events);
    });
    assert_eq!(events, []);
}

#[test]
fn being_placed_again_is_a_change() {
    // the object becomes the first one of its subsector
    let events = events_of(|mobj, events| {
        mobj.place(ORIGIN, SubsectorId(0), SectorId(0), events);
    });
    assert_eq!(events.len(), 1);
}

#[test]
fn flags_which_cannot_be_seen_are_not_reported() {
    let events = events_of(|mobj, events| {
        mobj.set_flags(ThingFlags::JUST_HIT, events);
        mobj.set_flags(ThingFlags::JUST_HIT.and(ThingFlags::FUZZY), events);
        mobj.set_health(10.0, events);
        mobj.set_health(-5.0, events);
    });
    let fuzzy = RenderFlags::FUZZY;
    let expected =
        [MobjEvent::FlagsChanged(fuzzy), MobjEvent::FlagsChanged(fuzzy.and(RenderFlags::DEAD))];
    assert_eq!(events, expected);
}

#[test]
fn the_visibility_approaches_its_target() {
    let events = events_of(|mobj, events| {
        mobj.target_visibility = 0.0;
        mobj.start_tic(events);
        assert_eq!(mobj.visibility(), 15.0 / 16.0);
    });
    assert_eq!(events, [MobjEvent::VisibilityChanged(15.0 / 16.0), MobjEvent::Ticked]);
}

#[test]
fn a_new_state_brings_its_duration_and_successor() {
    let events = events_of(|mobj, events| {
        mobj.enter_state(StateId(3), &state(6, Some(StateId(4))), events);
        assert_eq!((mobj.tics(), mobj.next_state), (6, Some(StateId(4))));
    });
    assert_eq!(events, [MobjEvent::StateEntered { state: StateId(3), tics: 6 }]);
}

#[test]
fn smooth_movements_take_two_to_ten_tics() {
    for (state_tics, expected) in [(-1, 2), (1, 2), (4, 4), (35, 10)] {
        let events = events_of(|mobj, events| {
            mobj.smooth_movement(ORIGIN, &state(state_tics, None), events);
        });
        assert_eq!(events, [MobjEvent::MovedSmoothly { from: ORIGIN, tics: expected }]);
    }
}

#[test]
fn another_type_keeps_the_health() {
    let mut other = thing();
    other.spawn_health = 5.0;
    other.speed = 10.0;
    other.fast = 2.0;
    other.radius = 30.0;
    other.translucency = 0.5;
    other.lights[0].kind = DynamicLightKind::Modulate;
    other.lights[0].radius = 64.0;
    let events = events_of(|mobj, events| {
        mobj.change_type(ThingTypeId(9), &other, true, events);
        assert_eq!((mobj.health(), mobj.speed), (1000.0, 20.0));
        assert_eq!((mobj.visibility(), mobj.target_visibility), (1.0, 0.5));
    });
    let expected = [
        MobjEvent::TypeChanged(ThingTypeId(9)),
        MobjEvent::SizeChanged { radius: 30.0, height: 56.0 },
        MobjEvent::SkinChanged(1),
        MobjEvent::LightFaded(64.0),
        MobjEvent::LightColoured(Some(Colour::WHITE)),
    ];
    assert_eq!(events, expected);
}

#[test]
fn the_sound_role_depends_on_the_kind_of_object() {
    with_new_mobj(|mobj, events| {
        assert_eq!(mobj.sound_role(), SoundRole::Object);
        mobj.set_extended_flags(ExtendedFlags::MONSTER, events);
        assert_eq!(mobj.sound_role(), SoundRole::Monster);
        mobj.set_player(Some(PlayerId(2)), events);
        assert_eq!(mobj.sound_role(), SoundRole::Player(PlayerId(2)));
    });
}

#[test]
fn sounds_are_events() {
    with_new_mobj(|mobj, events| {
        mobj.set_z(16.0, events);
        events.clear();
        mobj.start_sound(SoundId(3), SoundRole::Monster, SoundFlags::BOSS, events);
        mobj.stop_sounds(events);

        let source = SoundSource::Mobj(MobjId { index: 0, generation: 0 });
        let GameEvent::Sound(SoundEvent::Started(start)) = &events[0] else { panic!() };
        assert_eq!((start.sound, start.role), (SoundId(3), SoundRole::Monster));
        assert_eq!((start.source, start.flags), (source, SoundFlags::BOSS));
        assert_eq!(start.position, Some(Position::new(0.0, 0.0, 16.0)));
        assert_eq!(events[1], GameEvent::Sound(SoundEvent::Stopped(source)));
    });
}

#[test]
fn only_players_are_another_source_of_a_launch_sound() {
    let (mut mobjs, mut events) = (MobjStore::default(), Vec::new());
    let shooter = create(&mut mobjs, &thing(), &mut events);
    let rocket = create(&mut mobjs, &thing(), &mut events);
    let launch = |mobjs: &MobjStore| {
        let (shooter, rocket) = (mobjs.get(shooter).unwrap(), mobjs.get(rocket).unwrap());
        let mut events = Vec::new();
        rocket.start_launch_sound(shooter, SoundId(3), SoundFlags::NONE, &mut events);
        let GameEvent::Sound(SoundEvent::Started(start)) = &events[0] else { panic!() };
        (start.role, start.source, start.own_source.map(|(source, _)| source))
    };
    let (from_rocket, from_shooter) = (SoundSource::Mobj(rocket), SoundSource::Mobj(shooter));
    assert_eq!(launch(&mobjs), (SoundRole::Object, from_rocket, None));
    mobjs.get_mut(shooter).unwrap().set_player(Some(PlayerId(1)), &mut events);
    let role = SoundRole::Weapon(PlayerId(1));
    assert_eq!(launch(&mobjs), (role, from_rocket, Some(from_shooter)));
}
