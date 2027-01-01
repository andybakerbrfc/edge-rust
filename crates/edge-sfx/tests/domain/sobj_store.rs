//! Unit tests for `src/domain/sobj_store.rs`.

use edge_core::domain::{
    GameEvent, MobjEvent, MobjId, PlayerId, Position, SectorId, SoundEvent, SoundFlags, SoundId,
    SoundRole, SoundSource, SoundStart, SubsectorId,
};
use edge_sfx::domain::{SobjStore, SoundCategory};

const BGSIT1: SoundId = SoundId(0);
const FIRSHT: SoundId = SoundId(1);
const DOROPN: SoundId = SoundId(2);
const SWTCHN: SoundId = SoundId(3);

const ID: MobjId = MobjId { index: 0, generation: 0 };
const MONSTER: SoundSource = SoundSource::Mobj(ID);
const DOOR: SoundSource = SoundSource::Sector(SectorId(4));

fn start(sobjs: &mut SobjStore, sound: SoundId, role: SoundRole, source: SoundSource) {
    let position = (source != SoundSource::Interface).then(Position::default);
    let flags = SoundFlags::NONE;
    let start = SoundStart { sound, role, source, position, own_source: None, flags };
    send(sobjs, GameEvent::Sound(SoundEvent::Started(start)));
}

fn send(sobjs: &mut SobjStore, event: GameEvent) {
    sobjs.apply(&event, PlayerId(0));
}

fn moved(x: f32) -> GameEvent {
    let position = Position::new(x, 0.0, 0.0);
    GameEvent::Mobj { id: ID, event: MobjEvent::Moved { position, subsector: SubsectorId(0) } }
}

#[test]
fn silent_objects_are_not_kept() {
    let mut sobjs = SobjStore::default();
    send(&mut sobjs, moved(5.0));
    assert_eq!(sobjs.iter().count(), 0);
}

#[test]
fn sounds_move_with_their_object() {
    let mut sobjs = SobjStore::default();
    start(&mut sobjs, BGSIT1, SoundRole::Monster, MONSTER);
    start(&mut sobjs, DOROPN, SoundRole::Level, DOOR);
    send(&mut sobjs, moved(5.0));
    send(&mut sobjs, GameEvent::Mobj { id: ID, event: MobjEvent::ZChanged(8.0) });
    assert_eq!(sobjs.get(MONSTER).unwrap().position, Some(Position::new(5.0, 0.0, 8.0)));
    assert_eq!(sobjs.get(DOOR).unwrap().position, Some(Position::default()));
}

#[test]
fn stopping_ends_all_sounds_of_one_source() {
    let mut sobjs = SobjStore::default();
    start(&mut sobjs, BGSIT1, SoundRole::Monster, MONSTER);
    start(&mut sobjs, FIRSHT, SoundRole::Monster, MONSTER);
    start(&mut sobjs, DOROPN, SoundRole::Level, DOOR);
    assert_eq!(sobjs.get(MONSTER).unwrap().sounds.len(), 2);
    send(&mut sobjs, GameEvent::Sound(SoundEvent::Stopped(MONSTER)));
    assert!(sobjs.get(MONSTER).is_none());
    assert!(sobjs.get(DOOR).is_some());
}

#[test]
fn sounds_continue_when_their_object_is_removed() {
    let mut sobjs = SobjStore::default();
    start(&mut sobjs, FIRSHT, SoundRole::Object, MONSTER);
    send(&mut sobjs, GameEvent::Mobj { id: ID, event: MobjEvent::Removed });
    assert!(sobjs.get(MONSTER).is_some());
}

#[test]
fn the_sounds_of_the_interface_survive_the_end_of_a_level() {
    let mut sobjs = SobjStore::default();
    start(&mut sobjs, SWTCHN, SoundRole::Interface, SoundSource::Interface);
    start(&mut sobjs, DOROPN, SoundRole::Level, DOOR);
    send(&mut sobjs, GameEvent::Sound(SoundEvent::LevelStopped));
    let left: Vec<_> = sobjs.iter().map(|sobj| sobj.sounds[0].category).collect();
    assert_eq!(left, [SoundCategory::Interface]);
}

#[test]
fn an_object_is_forgotten_after_its_last_sound() {
    let mut sobjs = SobjStore::default();
    start(&mut sobjs, BGSIT1, SoundRole::Monster, MONSTER);
    start(&mut sobjs, FIRSHT, SoundRole::Monster, MONSTER);
    sobjs.retain_sounds(|_, sound| sound.sound != BGSIT1);
    assert_eq!(sobjs.get(MONSTER).unwrap().sounds[0].sound, FIRSHT);
    sobjs.retain_sounds(|_, _| false);
    assert!(sobjs.get(MONSTER).is_none());
}

#[test]
fn a_launch_sound_comes_from_the_displayed_player_or_the_projectile() {
    let rocket = SoundSource::Mobj(MobjId { index: 1, generation: 0 });
    let (here, there) = (Position::new(1.0, 0.0, 0.0), Position::new(9.0, 0.0, 0.0));
    let launched = GameEvent::Sound(SoundEvent::Started(SoundStart {
        sound: FIRSHT,
        role: SoundRole::Weapon(PlayerId(2)),
        source: rocket,
        position: Some(there),
        own_source: Some((SoundSource::Mobj(ID), here)),
        flags: SoundFlags::NONE,
    }));
    let origin = |displayed| {
        let mut sobjs = SobjStore::default();
        sobjs.apply(&launched, displayed);
        let sobj = sobjs.iter().next().unwrap();
        (sobj.source, sobj.position, sobj.sounds[0].category)
    };
    let own = (SoundSource::Mobj(ID), Some(here), SoundCategory::Weapon);
    assert_eq!(origin(PlayerId(2)), own);
    assert_eq!(origin(PlayerId(0)), (rocket, Some(there), SoundCategory::Opponent));
}
