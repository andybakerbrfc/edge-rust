//! Unit tests for `src/service/weapon_target.rs`.

use edge_core::domain::{AmmoKind, StateId, Weapon, WeaponFlags};
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

const READY: &str = "STATES(READY)=PISG:A:1:NORMAL:READY;";

fn weapon(fields: &str) -> Weapon {
    load(&[(DefKind::Weapons, &format!("[A] {READY} {fields}"))]).weapons.remove(0)
}

fn error(fields: &str) -> String {
    apply_error(DefKind::Weapons, &format!("[A] {READY} {fields}"))
}

#[test]
fn a_weapon_can_have_two_attacks() {
    let weapon = weapon(
        "AMMOTYPE=BULLETS; AMMOPERSHOT=1; SEC_AMMOTYPE=CELLS; SEC_AMMOPERSHOT=5;
        SPECIAL=NO_TRIGGER; STATES(SECATTACK)=PISG:B:1:NORMAL:SEC_SHOOT;",
    );
    let [first, second] = &weapon.attacks;
    assert_eq!((first.ammo, first.ammo_per_shot), (Some(AmmoKind::Bullet), 1));
    assert_eq!((second.ammo, second.ammo_per_shot), (Some(AmmoKind::Cell), 5));
    assert!(!first.special.contains(WeaponFlags::TRIGGER));
    assert!(second.special.contains(WeaponFlags::TRIGGER));
    assert_eq!((weapon.ready_state, second.attack_state), (Some(StateId(0)), Some(StateId(1))));
}

#[test]
fn a_shot_without_ammunition_needs_no_ammunition() {
    assert_eq!(weapon("AMMOTYPE=BULLETS;").attacks[0].ammo, None);
}

#[test]
fn a_clip_contains_whole_shots() {
    let fields = "AMMOTYPE=CELLS; AMMOPERSHOT=3; CLIPSIZE=10;";
    assert_eq!(weapon(fields).attacks[0].ammo_per_shot, 1);
    assert_eq!(error(fields), "AMMOPERSHOT=3 incompatible with CLIPSIZE=10");
}

#[test]
fn an_old_priority_makes_a_weapon_dangerous() {
    let weapon = weapon("PRIORITY=-1;");
    assert!(weapon.dangerous);
    assert_eq!(weapon.priority, 10);
}

#[test]
fn clear_all_only_hides_the_weapons() {
    let first = format!("[A] FREE=TRUE; {READY}");
    let second = format!("#CLEARALL\n[B] {READY}");
    let weapons = load(&[(DefKind::Weapons, &first), (DefKind::Weapons, &second)]).weapons;
    let found: Vec<_> = weapons.iter().map(|weapon| (weapon.no_cheat, weapon.auto_give)).collect();
    assert_eq!(found, [(true, false), (false, false)]);
}

#[test]
fn incomplete_weapons_are_errors() {
    let missing = "Weapon `A' has missing states.";
    assert_eq!(apply_error(DefKind::Weapons, "[A] KICK=1;"), missing);
    // This is also true if the weapon already has some.
    assert_eq!(apply_error(DefKind::Weapons, &format!("[A] {READY} [++A] KICK=1;")), missing);
    assert_eq!(
        error("SHARED_CLIP=TRUE;"),
        "SHARED_CLIP requires a clip weapon (missing CLIPSIZE)"
    );
    assert_eq!(
        error("SPECIAL=NO_PARTIAL; STATES(DISCARD)=PISG:A:1:NORMAL:NOTHING;"),
        "Cannot use DISCARD states with NO_PARTIAL special."
    );
    assert_eq!(error("ATTACK=X;"), "Unknown Attack: X");
}
