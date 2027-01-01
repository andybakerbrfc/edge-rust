//! Unit tests for `src/domain/rplayer_store.rs`.

use edge_core::domain::{GameEvent, PlayerAppearance, PlayerEvent, PlayerId};
use edge_renderer::domain::RplayerStore;

#[test]
fn players_come_and_go() {
    let mut players = RplayerStore::default();
    let appearance = PlayerAppearance::new("Player1".to_owned(), false);
    for id in [PlayerId(2), PlayerId(0)] {
        let event = PlayerEvent::Joined(Box::new(appearance.clone()));
        players.apply(&GameEvent::Player { id, event }, &[]);
    }
    assert_eq!(players.iter().map(|(id, _)| id).collect::<Vec<_>>(), [PlayerId(0), PlayerId(2)]);
    assert_eq!(players.get(PlayerId(2)).unwrap().appearance, appearance);

    players.apply(&GameEvent::Player { id: PlayerId(2), event: PlayerEvent::Removed }, &[]);
    assert_eq!(players.get(PlayerId(2)), None);

    // without `Joined`, this is nobody
    let event = PlayerEvent::HealthChanged(80.0);
    players.apply(&GameEvent::Player { id: PlayerId(2), event }, &[]);
    assert_eq!(players.get(PlayerId(2)), None);
}
