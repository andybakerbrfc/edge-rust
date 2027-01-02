//! Unit tests for `src/domain/player.rs`.

use edge_core::domain::{
    ArmourKind, GameEvent, HeldWeapon, MobjEvent, PlayerActions, PlayerAppearance, PlayerEvent,
    PlayerId, Powerup, StateId, ThingTypeId, Weapon, WeaponId, WeaponLayer,
};
use edge_playsim::domain::{MobjStore, Player, PlayerState, WeaponSelection};

use crate::common::{create, mobj_events, state, thing};

fn player() -> Player {
    Player::new(PlayerId(0), "Player1".to_owned(), false)
}

fn held(weapon: usize) -> HeldWeapon {
    let weapon = WeaponId(weapon);
    HeldWeapon { weapon, owned: true, removing: false, clips: [0; 2] }
}

fn player_events(events: &[GameEvent]) -> Vec<PlayerEvent> {
    let only_player = |event: &GameEvent| match event {
        GameEvent::Player { event, .. } => Some(event.clone()),
        _ => None,
    };
    events.iter().filter_map(only_player).collect()
}

#[test]
fn each_change_is_an_event_in_the_original_order() {
    let (mut player, mut events) = (player(), Vec::new());
    player.join(&mut events);
    player.set_health(80.0, &mut events);
    player.set_damage_count(20, &mut events);
    player.set_health(60.0, &mut events);
    // this changes nothing
    player.set_health(60.0, &mut events);
    player.set_bonus_count(0, &mut events);
    // used only by the simulation
    player.refire = 1;
    player.leave(&mut events);
    let appearance = PlayerAppearance::new("Player1".to_owned(), false);
    let expected = [
        PlayerEvent::Joined(Box::new(appearance)),
        PlayerEvent::HealthChanged(80.0),
        PlayerEvent::DamageCountChanged(20),
        PlayerEvent::HealthChanged(60.0),
        PlayerEvent::Removed,
    ];
    assert_eq!(player_events(&events), expected);
}

#[test]
fn the_status_bar_learns_what_the_player_does() {
    let (mut player, mut events) = (player(), Vec::new());
    player.set_attack_down([false, true], &mut events);
    player.set_attack_down_count(69, &mut events);
    player.set_pending_weapon(WeaponSelection::None, &mut events);
    player.set_attack_down_count(70, &mut events);
    player.set_pending_weapon(WeaponSelection::Weapon(0), &mut events);
    player.set_attack_down_count(71, &mut events);
    let attacking = PlayerActions::ATTACKING;
    let rampaging = attacking.and(PlayerActions::RAMPAGING);
    let changing = rampaging.and(PlayerActions::CHANGING_WEAPON);
    let expected = [attacking, rampaging, changing].map(PlayerEvent::ActionsChanged);
    assert_eq!(player_events(&events), expected);
}

#[test]
fn a_removed_attacker_is_forgotten() {
    let (mut mobjs, mut events) = (MobjStore::default(), Vec::new());
    let mut player = player();
    let imp = create(&mut mobjs, &thing(), &mut events);
    player.set_attacker(Some(imp), &mut events);
    player.clear_stale_attacker(&mobjs, &mut events);
    assert_eq!(player.attacker(), Some(imp));
    mobjs.remove(imp, &mut events);
    events.clear();
    player.clear_stale_attacker(&mobjs, &mut events);
    assert_eq!(player_events(&events), [PlayerEvent::AttackerChanged(None)]);
}

#[test]
fn a_weapon_state_is_always_an_event() {
    let mut player = player();
    let mut events = Vec::new();
    let states = [state(4, Some(StateId(1))), state(1, None)];
    player.enter_weapon_state(WeaponLayer::Flash, None, &mut events);
    assert_eq!(events, []);
    player.enter_weapon_state(WeaponLayer::Flash, Some((StateId(0), &states[0])), &mut events);
    player.enter_weapon_state(WeaponLayer::Flash, None, &mut events);
    let entered = |state| GameEvent::Player {
        id: PlayerId(0),
        event: PlayerEvent::WeaponStateEntered { layer: WeaponLayer::Flash, state, tics: 4 },
    };
    assert_eq!(events, [entered(Some(StateId(0))), entered(None)]);
    assert_eq!(player.action_layer, WeaponLayer::Flash);
    // the time of a removed sprite stays, as in C++
    assert_eq!(player.sprite(WeaponLayer::Flash).tics, 4);
    assert_eq!(player.overlays[WeaponLayer::Flash as usize].next_state, None);
}

#[test]
fn a_reborn_player_keeps_the_frags_but_not_the_weapons() {
    let mut player = player();
    player.set_weapon(0, Some(held(0)), &mut Vec::new());
    player.raise_weapon(Some(0), &mut Vec::new());
    player.set_frags(5, &mut Vec::new());
    player.set_god_mode(true, &mut Vec::new());
    player.set_health(-3.0, &mut Vec::new());
    player.remembered_attack[0] = Some(StateId(1));
    player.state = PlayerState::Reborn;
    let mut events = Vec::new();
    player.reborn(&mut events);
    assert!(player_events(&events).contains(&PlayerEvent::HealthChanged(0.0)));
    assert_eq!(player.state, PlayerState::Live);
    assert_eq!((player.frags(), player.health()), (5, 0.0));
    assert!(player.weapons().iter().all(|held| held.is_none()));
    assert_eq!((player.ready_weapon(), player.god_mode()), (None, false));
    assert_eq!(player.remembered_attack, [None; 2]);
    assert_eq!(player.appearance().name, "Player1");
}

#[test]
fn powerups_are_kept_only_in_a_hub() {
    let (mut mobjs, mut events) = (MobjStore::default(), Vec::new());
    let mut player = player();
    let body = create(&mut mobjs, &thing(), &mut events);
    player.set_mobj(Some(body), &mut events);
    events.clear();
    player.set_power(Powerup::Berserk, -1.0, &mut Vec::new());
    player.set_damage_count(20, &mut Vec::new());
    player.finish_level(true, &mobjs, &mut events);
    let expected = [MobjEvent::ExtraLightChanged(0), MobjEvent::EffectColourmapChanged(None)];
    assert_eq!(mobj_events(&events), expected);
    assert_eq!((player.power(Powerup::Berserk), player.damage_count()), (-1.0, 0));
    player.finish_level(false, &mobjs, &mut events);
    assert_eq!(player.power(Powerup::Berserk), 0.0);
}

#[test]
fn powerups_have_an_effect_on_the_view() {
    let (mut mobjs, mut events) = (MobjStore::default(), Vec::new());
    let mut player = player();
    let body = create(&mut mobjs, &thing(), &mut events);
    player.set_mobj(Some(body), &mut events);
    let effect = |player: &Player| {
        let mut events = Vec::new();
        player.show_effects(&mobjs, &mut events);
        match &mobj_events(&events)[..] {
            [MobjEvent::EffectColourmapChanged(name), MobjEvent::EffectTicsChanged(tics)] => {
                (name.clone(), *tics)
            }
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(effect(&player), (None, 0));
    player.set_power(Powerup::NightVision, 9.5, &mut Vec::new());
    assert_eq!(effect(&player), (Some("ALLGREEN".to_owned()), 9));
    player.set_power(Powerup::Infrared, 1000.0, &mut Vec::new());
    assert_eq!(effect(&player), (None, 175));
    player.set_power(Powerup::Invulnerable, 20.0, &mut Vec::new());
    assert_eq!(effect(&player), (Some("ALLWHITE".to_owned()), 20));
}

#[test]
fn the_status_bar_lights_up_the_keys_of_owned_weapons() {
    let mut weapons = vec![Weapon::new("FIST".to_owned()), Weapon::new("SHOTGUN".to_owned())];
    weapons.push(Weapon::new("SECRET".to_owned()));
    weapons[0].bind_key = 1;
    weapons[1].bind_key = 3;
    weapons[2].bind_key = -1;
    let mut player = player();
    player.set_weapon(0, Some(held(0)), &mut Vec::new());
    let removing = HeldWeapon { owned: false, removing: true, ..held(1) };
    player.set_weapon(1, Some(removing), &mut Vec::new());
    player.set_weapon(2, Some(held(2)), &mut Vec::new());
    player.update_available_weapons(&weapons, &mut Vec::new());
    let available = player.appearance().available_weapons;
    let lit: Vec<usize> = (0..10).filter(|&key| available[key]).collect();
    assert_eq!(lit, [1]);
}

#[test]
fn the_total_armour_has_a_limit() {
    let mut player = player();
    player.armour_types = [Some(ThingTypeId(0)); ArmourKind::COUNT];
    player.set_armour(ArmourKind::Green, 100.0, &mut Vec::new());
    player.set_armour(ArmourKind::Red, 50.0, &mut Vec::new());
    player.update_total_armour(&mut Vec::new());
    assert_eq!(player.appearance().total_armour, 150.0);
    let worn = player.armour_types.map(|armour_type| armour_type.is_some());
    assert_eq!(worn, [true, false, false, false, true]);

    player.set_armour(ArmourKind::Blue, 900.0, &mut Vec::new());
    player.update_total_armour(&mut Vec::new());
    assert_eq!(player.appearance().total_armour, 999.0);
}
