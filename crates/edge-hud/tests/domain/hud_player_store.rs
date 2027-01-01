//! Unit tests for `src/domain/hud_player_store.rs`.

use edge_core::domain::{
    Angle, ClassSet, GameEvent, MobjEvent, MobjId, PlayerEvent, PlayerId, Position, RenderFlags,
};
use edge_hud::domain::HudPlayerStore;

use crate::common::{BODY, IMP, appearance, mobj};

fn players(ids: &[usize]) -> HudPlayerStore {
    let mut players = HudPlayerStore::default();
    for &id in ids {
        let event = PlayerEvent::Joined(Box::new(appearance()));
        players.apply(&GameEvent::Player { id: PlayerId(id), event });
    }
    players
}

#[test]
fn players_come_and_go() {
    let mut players = players(&[0, 3]);
    assert_eq!(players.count(), 2);
    assert_eq!(players.get(PlayerId(3)).unwrap().appearance, appearance());
    players.apply(&GameEvent::Player { id: PlayerId(3), event: PlayerEvent::Removed });
    assert_eq!(players.count(), 1);
}

#[test]
fn scripts_start_with_the_console_player_and_then_the_displayed_one() {
    let players = players(&[0, 2, 5, 7]);
    let who = |index| players.who(index, PlayerId(0), PlayerId(5)).map(|id| id.0);
    assert_eq!([0, 1, 2, 3, 4].map(who), [Some(0), Some(5), Some(7), Some(0), None]);
}

#[test]
fn the_objects_of_a_player_are_followed() {
    let mut players = players(&[0]);
    let mut apply = |id: MobjId, event| {
        players.apply(&GameEvent::Mobj { id, event });
        players.get(PlayerId(0)).unwrap().clone()
    };
    let position = Position::new(1.0, 2.0, 3.0);
    // the player has joined before the map objects are known
    assert_eq!(apply(BODY, MobjEvent::Created(mobj(0, position))).body.unwrap().floor, 0.0);
    apply(IMP, MobjEvent::Created(mobj(1, position)));
    let angle = Angle::QUARTER;
    apply(BODY, MobjEvent::Turned { angle, vertical_angle: Angle::ZERO });
    apply(BODY, MobjEvent::ZChanged(9.0));
    apply(BODY, MobjEvent::SideChanged(ClassSet(1)));
    let player = apply(BODY, MobjEvent::FlagsChanged(RenderFlags::CROUCHING));
    let body = player.body.unwrap();
    assert_eq!((body.angle, body.position.z, body.side), (angle, 9.0, ClassSet(1)));
    assert!(player.is_crouching());
    assert_eq!(player.attacker, None);
}

#[test]
fn a_removed_attacker_stays_until_the_simulation_forgets_it() {
    let mut players = players(&[0]);
    let id = PlayerId(0);
    let created = MobjEvent::Created(mobj(1, Position::default()));
    players.apply(&GameEvent::Mobj { id: IMP, event: created });
    players.apply(&GameEvent::Player { id, event: PlayerEvent::DamageCountChanged(5) });
    players.apply(&GameEvent::Player { id, event: PlayerEvent::AttackerChanged(Some(IMP)) });
    assert_eq!(players.get(id).unwrap().hurt_by(), "enemy");
    players.apply(&GameEvent::Mobj { id: IMP, event: MobjEvent::Removed });
    assert_eq!(players.get(id).unwrap().hurt_by(), "enemy");
    players.apply(&GameEvent::Player { id, event: PlayerEvent::AttackerChanged(None) });
    assert_eq!(players.get(id).unwrap().hurt_by(), "other");
}
