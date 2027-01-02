//! Unit tests for `src/domain/robj_store.rs`.

use edge_core::domain::{
    Angle, ClassSet, GameEvent, MobjAppearance, MobjEvent, MobjId, Position, RenderFlags,
    SoundEvent, SubsectorId, ThingTypeId,
};
use edge_renderer::domain::RobjStore;

const ID: MobjId = MobjId { index: 3, generation: 1 };

fn created() -> GameEvent {
    let appearance = MobjAppearance {
        thing_type: ThingTypeId(0),
        position: Position::default(),
        subsector: SubsectorId(0),
        angle: Angle::ZERO,
        vertical_angle: Angle::ZERO,
        radius: 16.0,
        height: 56.0,
        floor: 0.0,
        ceiling: 128.0,
        state: None,
        tics: 0,
        flags: RenderFlags::NONE,
        visibility: 1.0,
        player: None,
        side: ClassSet::EMPTY,
    };
    GameEvent::Mobj { id: ID, event: MobjEvent::Created(appearance) }
}

#[test]
fn objects_exist_from_their_creation_to_their_removal() {
    let mut robjs = RobjStore::default();
    robjs.apply(&created(), &[]);
    let fading = MobjEvent::VisibilityChanged(0.5);
    robjs.apply(&GameEvent::Mobj { id: ID, event: fading }, &[]);
    assert_eq!(robjs.get(ID).unwrap().appearance.visibility, 0.5);
    assert_eq!(robjs.iter().count(), 1);

    robjs.apply(&GameEvent::Mobj { id: ID, event: MobjEvent::Removed }, &[]);
    assert!(robjs.get(ID).is_none());
}

#[test]
fn sounds_have_no_effect() {
    let mut robjs = RobjStore::default();
    robjs.apply(&created(), &[]);
    let before = robjs.clone();
    robjs.apply(&GameEvent::Sound(SoundEvent::LevelStopped), &[]);
    assert_eq!(robjs, before);
}
