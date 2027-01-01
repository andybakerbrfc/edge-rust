//! Unit tests for `src/domain/rplayer.rs`.

use edge_core::domain::{
    ModelFrame, PlayerAppearance, PlayerEvent, State, StateGraphic, StateId, WeaponLayer,
};
use edge_renderer::domain::Rplayer;

fn model(name: &str) -> State {
    State {
        graphic: StateGraphic::Model {
            name: Some(name.to_owned()),
            frame: ModelFrame::Number(0),
        },
        bright: 0,
        is_weapon: true,
        tics: 4,
        label: None,
        action: None,
        next: None,
        jump: None,
    }
}

fn player() -> Rplayer {
    Rplayer::new(PlayerAppearance::new("Player1".to_owned(), false))
}

fn entered(layer: WeaponLayer, state: usize) -> PlayerEvent {
    PlayerEvent::WeaponStateEntered { layer, state: Some(StateId(state)), tics: 4 }
}

#[test]
fn the_model_of_a_weapon_changes_gradually() {
    let states = [model("GUN"), model("GUN")];
    let mut player = player();
    player.apply(&entered(WeaponLayer::Weapon, 0), &states);
    assert_eq!(player.last_weapon_state, None);
    player.apply(&entered(WeaponLayer::Weapon, 1), &states);
    assert_eq!(player.last_weapon_state, Some(StateId(0)));

    let layer = WeaponLayer::Weapon;
    player.apply(&PlayerEvent::WeaponTicsChanged { layer, tics: 3 }, &states);
    assert_eq!(player.weapon_progress(&states), 0.5);

    player.apply(&PlayerEvent::WeaponRaised(Some(0)), &states);
    assert_eq!(player.weapon_progress(&states), 0.0);
}

/// Number 23 in `docs/observed-bugs.md`.
#[test]
fn a_flash_interrupts_the_gradual_change() {
    let states = [model("GUN"), model("GUN"), model("FLASH")];
    let mut player = player();
    player.apply(&entered(WeaponLayer::Weapon, 0), &states);
    player.apply(&entered(WeaponLayer::Weapon, 1), &states);
    player.apply(&entered(WeaponLayer::Flash, 2), &states);
    assert_eq!(player.last_weapon_state, None);
}

#[test]
fn removing_a_flash_does_not_interrupt_it() {
    let states = [model("GUN"), model("GUN")];
    let mut player = player();
    player.apply(&entered(WeaponLayer::Weapon, 0), &states);
    player.apply(&entered(WeaponLayer::Weapon, 1), &states);
    let layer = WeaponLayer::Flash;
    player.apply(&PlayerEvent::WeaponStateEntered { layer, state: None, tics: 0 }, &states);
    assert_eq!(player.last_weapon_state, Some(StateId(0)));
}
