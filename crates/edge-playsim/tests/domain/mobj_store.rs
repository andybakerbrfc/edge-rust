//! Unit tests for `src/domain/mobj_store.rs`.

use edge_core::domain::{
    Colour, DynamicLightKind, GameEvent, MobjEvent, MobjId, SoundEvent, SoundSource,
};
use edge_playsim::domain::{MobjStore, MobjStoreError};

use crate::common::{create, mobj_events, thing};

fn three() -> (MobjStore, [MobjId; 3], Vec<GameEvent>) {
    let (mut mobjs, mut events) = (MobjStore::default(), Vec::new());
    let ids = [(); 3].map(|_| create(&mut mobjs, &thing(), &mut events));
    events.clear();
    (mobjs, ids, events)
}

fn ids(mobjs: &MobjStore) -> Vec<MobjId> {
    mobjs.iter().map(|mobj| mobj.id()).collect()
}

fn stopped(id: MobjId) -> GameEvent {
    GameEvent::Sound(SoundEvent::Stopped(SoundSource::Mobj(id)))
}

#[test]
fn the_newest_object_comes_first() {
    let (mobjs, [a, b, c], _) = three();
    assert_eq!(ids(&mobjs), [c, b, a]);
    assert_eq!((mobjs.first(), mobjs.after(c), mobjs.after(a)), (Some(c), Some(b), None));
}

#[test]
fn each_object_can_be_taken_out_of_the_list() {
    for removed in 0..3 {
        let (mut mobjs, all, mut events) = three();
        mobjs.remove(all[removed], &mut events);
        let mut expected = all.to_vec();
        expected.remove(removed);
        expected.reverse();
        assert_eq!(ids(&mobjs), expected);
        assert_eq!(mobjs.after(all[removed]), None);
    }
}

#[test]
fn a_new_object_is_reported_with_its_skin_and_light() {
    let (mut mobjs, mut events) = (MobjStore::default(), Vec::new());
    let mut definition = thing();
    definition.model_skin = 3;
    definition.lights[0].kind = DynamicLightKind::Add;
    definition.lights[0].radius = 48.0;
    let id = create(&mut mobjs, &definition, &mut events);
    let expected = [
        MobjEvent::Created(mobjs.get(id).unwrap().appearance()),
        MobjEvent::SkinChanged(3),
        MobjEvent::LightSet(48.0),
        MobjEvent::LightColoured(Some(Colour::WHITE)),
    ];
    assert_eq!(mobj_events(&events), expected);
}

#[test]
fn removed_objects_stay_readable_for_three_seconds() {
    let (mut mobjs, [a, ..], mut events) = three();
    mobjs.remove(a, &mut events);
    for _ in 0..104 {
        mobjs.delete_removed(&mut events);
        assert!(mobjs.get(a).unwrap().is_removed());
    }
    assert_eq!(events, [GameEvent::Mobj { id: a, event: MobjEvent::Removed }]);

    // their sounds end only now
    events.clear();
    mobjs.delete_removed(&mut events);
    assert!(mobjs.get(a).is_none());
    assert_eq!(events, [stopped(a)]);
}

#[test]
fn removing_an_object_twice_has_no_effect() {
    let (mut mobjs, [a, ..], mut events) = three();
    mobjs.remove(a, &mut events);
    mobjs.remove(a, &mut events);
    assert_eq!(events.len(), 1);
}

#[test]
fn removed_objects_report_no_changes() {
    let (mut mobjs, [a, ..], mut events) = three();
    mobjs.remove(a, &mut events);
    events.clear();
    mobjs.get_mut(a).unwrap().set_z(99.0, &mut events);
    assert_eq!(events, []);
}

#[test]
fn an_old_id_does_not_find_a_new_object_in_the_same_place() {
    let (mut mobjs, [a, b, c], mut events) = three();
    mobjs.clear(&mut events);
    for id in [a, b, c] {
        assert!(events.contains(&stopped(id)));
    }
    let new = create(&mut mobjs, &thing(), &mut events);
    assert!([a, b, c].iter().any(|old| old.index == new.index));
    assert!(mobjs.get(a).is_none() && mobjs.get(b).is_none() && mobjs.get(c).is_none());
    assert_eq!(ids(&mobjs), [new]);
}

#[test]
fn references_to_removed_objects_are_forgotten() {
    let (mut mobjs, [a, b, c], mut events) = three();
    let mobj = mobjs.get_mut(a).unwrap();
    (mobj.target, mobj.source, mobj.above) = (Some(b), Some(c), Some(b));
    mobjs.remove(b, &mut events);

    // until the object thinks again, it still knows them
    assert_eq!(mobjs.get(a).unwrap().target, Some(b));
    mobjs.clear_stale_references(a);
    let mobj = mobjs.get(a).unwrap();
    assert_eq!((mobj.target, mobj.source, mobj.above), (None, Some(c), None));
}

#[test]
fn objects_keep_their_identifiers_in_a_savegame() {
    let (mut mobjs, [a, b, c], mut events) = three();
    mobjs.get_mut(a).unwrap().target = Some(c);
    mobjs.get_mut(c).unwrap().target = Some(b);
    mobjs.get_mut(c).unwrap().tunnel_hits = [Some(b), Some(a)];
    mobjs.remove(b, &mut events);

    let mut loaded = MobjStore::restore(mobjs.saved()).unwrap();
    assert_eq!(ids(&loaded), [c, a]);
    assert_eq!(loaded.get(a).unwrap().target, Some(c));
    assert_eq!(loaded.get(c).unwrap().target, None, "removed objects are not saved");
    assert_eq!(loaded.get(c).unwrap().tunnel_hits, [None, Some(a)]);
    let created = |event: &GameEvent| match event {
        GameEvent::Mobj { id, event: MobjEvent::Created(_) } => *id,
        other => panic!("{other:?}"),
    };
    assert_eq!(loaded.loaded().iter().map(created).collect::<Vec<_>>(), [a, c]);

    // the place of b is used again, but not its identifier
    let new = create(&mut loaded, &thing(), &mut events);
    assert_eq!(new.index, b.index);
    assert_ne!(new, b);
    assert_eq!(ids(&loaded), [new, c, a]);
}

#[test]
fn damaged_savegames_are_errors() {
    let (mut mobjs, [a, b, _], mut events) = three();
    mobjs.get_mut(a).unwrap().source = Some(b);
    let saved = mobjs.saved();
    let error = |saved| MobjStore::restore(saved).unwrap_err();

    let twice = [&saved[..], &saved[..1]].concat();
    assert_eq!(error(twice), MobjStoreError::DuplicateId(saved[0].id()));
    let missing = vec![saved[0].clone(), saved[2].clone()];
    let expected = MobjStoreError::UnknownReference { object: a, reference: b };
    assert_eq!(error(missing), expected);

    mobjs.remove(b, &mut events);
    let removed = vec![mobjs.get(b).unwrap().clone()];
    assert_eq!(error(removed), MobjStoreError::Removed(b));
}
