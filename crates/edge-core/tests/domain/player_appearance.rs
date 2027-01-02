//! Unit tests for `src/domain/player_appearance.rs`.

use edge_core::domain::{
    HeldWeapon, PlayerAppearance, PlayerEvent, Powerup, StateId, WeaponId, WeaponLayer,
};

fn player() -> PlayerAppearance {
    PlayerAppearance::new("Player1".to_owned(), false)
}

#[test]
fn only_a_difference_is_a_change() {
    let mut player = player();
    let event = PlayerEvent::PowerChanged { powerup: Powerup::Scuba, amount: 5.0 };
    assert!(player.apply(&event));
    assert!(!player.apply(&event));
    assert_eq!(player.power(Powerup::Scuba), 5.0);
    assert!(!player.apply(&PlayerEvent::WeaponSkinChanged { slot: 0, skin: 3 }));
}

#[test]
fn all_values_of_an_event_are_used() {
    let mut player = player();
    let layer = WeaponLayer::Flash;
    assert!(player.apply(&PlayerEvent::WeaponMoved { layer, x: 1.0, y: 2.0 }));
    assert!(player.apply(&PlayerEvent::WeaponMoved { layer, x: 1.0, y: 3.0 }));
    let state = Some(StateId(7));
    assert!(player.apply(&PlayerEvent::WeaponStateEntered { layer, state, tics: 4 }));
    let sprite = player.sprite(layer);
    assert_eq!((sprite.x, sprite.y, sprite.state, sprite.tics), (1.0, 3.0, state, 4));
}

#[test]
fn the_weapon_in_the_hands_is_in_a_slot() {
    let mut player = player();
    let weapon = HeldWeapon { weapon: WeaponId(3), owned: true, removing: false, clips: [0; 2] };
    player.apply(&PlayerEvent::WeaponChanged { slot: 2, weapon: Some(weapon) });
    assert_eq!(player.held_weapon(), None);
    player.apply(&PlayerEvent::WeaponRaised(Some(2)));
    assert_eq!(player.held_weapon(), Some(&weapon));
}
