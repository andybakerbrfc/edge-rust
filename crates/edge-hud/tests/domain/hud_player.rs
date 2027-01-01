//! Unit tests for `src/domain/hud_player.rs`.

use edge_core::domain::{
    Ammo, AmmoKind, Angle, ClassSet, Definitions, HeldWeapon, Keys, PlayerActions, PlayerAppearance,
    Position, Powerup, ThingType, Weapon, WeaponId,
};
use edge_hud::domain::{AttackerRelation, HudObject, HudPlayer};

use crate::common::{BODY, IMP, appearance, mobj, player};

fn definitions() -> Definitions {
    let mut marine = ThingType::new("OUR_HERO".to_owned(), -1);
    marine.spawn_health = 200.0;
    marine.lung_capacity = 700;
    let mut pistol = Weapon::new("PISTOL".to_owned());
    pistol.bind_key = 2;
    pistol.attacks[0].ammo = Some(AmmoKind::Bullet);
    pistol.attacks[0].ammo_per_shot = 2;
    pistol.attacks[0].clip_size = 12;
    Definitions {
        things: vec![marine, ThingType::new("IMP".to_owned(), 3001)],
        weapons: vec![pistol],
        ..Default::default()
    }
}

fn with_pistol() -> PlayerAppearance {
    let weapon = WeaponId(0);
    let held = HeldWeapon { weapon, owned: true, removing: false, clips: [7, 0] };
    let mut appearance = appearance();
    appearance.weapons[4] = Some(held);
    appearance.ready_weapon = Some(4);
    appearance.ammo[AmmoKind::Bullet as usize] = Ammo { amount: 50, limit: 200 };
    appearance
}

/// A player who was hurt by a monster at this position.
fn hurt(x: f32, y: f32) -> HudPlayer {
    let mut hurt = player(PlayerAppearance { damage_count: 9, ..appearance() });
    hurt.appearance.attacker = Some(IMP);
    hurt.attacker = Some(HudObject::new(&mobj(1, Position::new(x, y, 0.0))));
    hurt
}

#[test]
fn health_and_air_are_percentages() {
    let healthy = player(PlayerAppearance { air_in_lungs: 350, ..appearance() });
    assert_eq!(healthy.health(&definitions()), 50.0);
    assert_eq!(healthy.air_in_lungs(&definitions()), 50.0);

    // a player who is nearly dead does not have 0
    let dying = player(PlayerAppearance { health: 0.5, air_in_lungs: -1, ..appearance() });
    assert_eq!(dying.health(&definitions()), 1.0);
    assert_eq!(dying.air_in_lungs(&definitions()), 0.0);
}

#[test]
fn numbers_in_scripts_start_at_one() {
    let mut appearance = with_pistol();
    appearance.armours[0] = 33.3;
    appearance.keys = Keys::BLUE_CARD;
    appearance.powers[Powerup::Berserk as usize] = 70.0;
    let player = player(appearance);
    assert_eq!([0, 1, 5, 6].map(|i| player.armour(i)), [None, Some(34.0), Some(0.0), None]);
    assert_eq!([0, 1, 2, 17].map(|i| player.has_key(i)), [None, Some(true), Some(false), None]);
    assert_eq!([0, 1, 2, 17].map(|i| player.has_power(i)), [None, Some(false), Some(true), None]);
    assert_eq!(player.power_left(2), Some(2.0));
    assert_eq!([0, 1, 17].map(|i| player.ammo(i)), [None, Some(50), None]);
    assert_eq!(player.ammo_limit(1), Some(200));
    assert_eq!([0, 1, 2, 3].map(|i| player.clip_ammo(i)), [None, Some(7), Some(0), None]);
}

#[test]
fn the_cheat_looks_like_invulnerability() {
    let actions = PlayerActions::GOD_MODE;
    let player = player(PlayerAppearance { actions, ..appearance() });
    assert_eq!(player.has_power(1), Some(true));
    assert_eq!(player.power_left(1), Some(0.0));
}

#[test]
fn the_weapon_in_the_hands() {
    let definitions = definitions();
    let mut player = player(with_pistol());
    assert_eq!(player.current_weapon(&definitions), "PISTOL");
    assert_eq!(player.current_weapon_slot(&definitions), 2);
    assert!(player.has_weapon("pis_tol", &definitions));
    assert_eq!(player.ammo_type(1, &definitions), Some(1));
    assert_eq!(player.ammo_type(2, &definitions), Some(0));
    assert_eq!(player.ammo_per_shot(1, &definitions), Some(2));
    assert_eq!(player.clip_size(1, &definitions), Some(12));
    assert!(!player.clip_is_shared(&definitions));

    player.appearance.actions = PlayerActions::CHANGING_WEAPON;
    assert_eq!(player.current_weapon(&definitions), "change");
    player.appearance.weapons[4].as_mut().unwrap().removing = true;
    assert!(!player.has_weapon("PISTOL", &definitions));
}

#[test]
fn a_player_without_a_weapon() {
    let player = player(appearance());
    assert_eq!(player.current_weapon(&definitions()), "none");
    assert_eq!(player.current_weapon_slot(&definitions()), -1);
    assert_eq!(player.main_ammo(&definitions()), 0);
    assert_eq!(player.clip_size(1, &definitions()), Some(0));
}

#[test]
fn the_main_ammo_includes_the_clip() {
    let mut definitions = definitions();
    let player = player(with_pistol());
    assert_eq!(player.main_ammo(&definitions), 57);
    definitions.weapons[0].show_clip = true;
    assert_eq!(player.main_ammo(&definitions), 3);
    definitions.weapons[0].attacks[0].ammo = None;
    assert_eq!(player.main_ammo(&definitions), 0);
}

#[test]
fn angles_are_in_degrees() {
    let mut player = player(appearance());
    let body = player.body.as_mut().unwrap();
    body.angle = Angle::from_degrees(270.0);
    body.vertical_angle = Angle::from_degrees(-45.0);
    assert_eq!((player.angle(), player.vertical_angle()), (270.0, -45.0));
}

#[test]
fn some_actions_are_known_from_the_map_object() {
    let mut player = player(appearance());
    assert_eq!((player.is_on_ground(), player.is_crouching()), (true, false));
    let body = player.body.as_mut().unwrap();
    body.position.z = 0.5;
    body.is_crouching = true;
    assert_eq!((player.is_on_ground(), player.is_crouching()), (false, true));
    player.body = None;
    assert_eq!((player.is_on_ground(), player.is_crouching()), (false, false));
}

#[test]
fn who_has_hurt_the_player() {
    let definitions = definitions();
    let mut imp = hurt(0.0, 64.0);
    assert_eq!((imp.hurt_by(), imp.hurt_by_thing(&definitions)), ("enemy", "IMP"));
    imp.attacker.as_mut().unwrap().side = ClassSet(0b110);
    imp.body.as_mut().unwrap().side = ClassSet(0b001);
    assert_eq!(imp.attacker_relation(), Some(AttackerRelation::Enemy));
    imp.body.as_mut().unwrap().side = ClassSet(0b011);
    assert_eq!((imp.hurt_by(), imp.hurt_by_thing(&definitions)), ("friend", "IMP"));

    let mut oneself = imp.clone();
    oneself.appearance.attacker = Some(BODY);
    assert_eq!((oneself.hurt_by(), oneself.hurt_by_thing(&definitions)), ("self", ""));
    assert_eq!((oneself.hurt_direction(), oneself.hurt_angle()), (0, 0.0));

    let mut floor = imp;
    floor.attacker = None;
    assert_eq!(floor.hurt_by(), "other");
    floor.appearance.damage_count = 0;
    assert_eq!(floor.hurt_by(), "");
}

#[test]
fn from_where_the_player_was_hurt() {
    let direction = |x, y| hurt(x, y).hurt_direction();
    assert_eq!(direction(64.0, 0.0), 0);
    assert_eq!(direction(0.0, 64.0), -1);
    assert_eq!(direction(0.0, -64.0), 1);
    assert_eq!(direction(-64.0, 0.0), 0);
    assert_eq!(hurt(0.0, 64.0).hurt_angle().round(), 90.0);
}
