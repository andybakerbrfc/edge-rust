//! Unit tests for `src/service/thing_target.rs`.

use edge_core::domain::{
    BenefitKind, Definitions, ExtendedFlags, HyperFlags, PickupEffect, Powerup, ThingFlags,
    ThingType,
};
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

fn things(text: &str) -> Vec<ThingType> {
    load(&[(DefKind::Things, text)]).things
}

fn thing(fields: &str) -> ThingType {
    things(&format!("[A:1] {fields}")).remove(0)
}

fn error(fields: &str) -> String {
    apply_error(DefKind::Things, &format!("[A:1] {fields}"))
}

#[test]
fn a_changed_thing_becomes_the_last_one() {
    let list = things("[A:1] MASS=5; [B:2] MASS=6; [++A] SPEED=3; [C:3]");
    let found: Vec<_> = list.iter().map(|t| (t.name.as_str(), t.number, t.mass)).collect();
    assert_eq!(found, [("B", 2, 6.0), ("A", 1, 5.0), ("C", 3, 100.0)]);
}

#[test]
fn an_extended_thing_can_get_a_new_number() {
    assert_eq!(things("[A:1] [++A:5]")[0].number, 5);
    // A replaced one always gets it.
    assert_eq!(things("[A:1] [A]")[0].number, 0);
}

#[test]
fn specials_are_in_three_lists() {
    let thing = thing("SPECIAL=SOLID,NO_GRAVITY,MONSTER,NO_GRUDGE,HOVER,NOSHADOW;");
    assert_eq!(thing.flags, ThingFlags::SOLID.and(ThingFlags::NO_GRAVITY));
    assert_eq!(thing.extended_flags, ExtendedFlags::MONSTER.and(ExtendedFlags::NO_GRUDGE));
    assert_eq!(thing.hyper_flags, HyperFlags::HOVER);
    assert_eq!(thing.shadow_translucency, 0.0);
}

#[test]
fn some_specials_imply_others() {
    let thing = thing("SPECIAL=COUNT_AS_KILL,COUNT_AS_ITEM,SHOOTABLE,MISSILE;");
    assert!(thing.extended_flags.contains(ExtendedFlags::MONSTER));
    assert!(thing.extended_flags.contains(ExtendedFlags::CROSS_LINES));
    assert!(thing.hyper_flags.contains(HyperFlags::FORCE_PICKUP.and(HyperFlags::PUSHABLE)));
}

#[test]
fn a_benefit_replaces_an_earlier_one_of_the_same_kind() {
    let thing = thing("PICKUP_BENEFIT=HEALTH(5),BULLETS(1),HEALTH(7:200);");
    let found: Vec<_> = thing.pickup_benefits.items.iter().map(|b| (b.amount, b.limit)).collect();
    assert_eq!(found, [(7.0, 200.0), (1.0, 1.0)]);
}

fn with_fist(text: &str) -> Definitions {
    let fist = (DefKind::Weapons, "[FIST] STATES(READY)=PUNG:A:1:NORMAL:READY;");
    load(&[fist, (DefKind::Things, text)])
}

#[test]
fn the_berserk_powerup_switches_to_the_fist() {
    let definitions = with_fist("[A] PICKUP_BENEFIT=POWERUP_BERSERK(60);");
    let thing = &definitions.things[0];
    assert_eq!(thing.pickup_benefits.items[0].kind, BenefitKind::Powerup(Powerup::Berserk));
    let fist = PickupEffect::SwitchWeapon(Some("FIST".to_owned()));
    let expected = [fist, PickupEffect::KeepPowerup(Powerup::Berserk)];
    assert_eq!(thing.pickup_effects.items, expected);
}

#[test]
fn effects_are_for_screens_weapons_and_powerups() {
    let effects = thing("PICKUP_EFFECT=SCREEN_EFFECT(4:0.5),SWITCH_WEAPON(X);").pickup_effects;
    let expected = [PickupEffect::Screen { slot: 4, time: 0.5 }, PickupEffect::SwitchWeapon(None)];
    assert_eq!(effects.items, expected);
}

/// Number 17 in `docs/observed-bugs.md`.
#[test]
fn the_effect_of_a_powerup_is_for_another_one() {
    let effects = thing("PICKUP_EFFECT=POWERUP_ACIDSUIT(3);").pickup_effects.items;
    assert_eq!(effects, [PickupEffect::Powerup { powerup: Powerup::AllMap, slot: 3 }]);
}

/// Number 14 in `docs/observed-bugs.md`.
#[test]
fn a_template_shares_its_lists() {
    let text = "[A] PICKUP_BENEFIT=HEALTH(5); [B] TEMPLATE=A; PICKUP_BENEFIT=CELLS(1);";
    for thing in things(text) {
        assert_eq!(thing.pickup_benefits.items.len(), 2, "{}", thing.name);
    }
    // An empty list is not shared.
    let list = things("[A] [B] TEMPLATE=A; PICKUP_BENEFIT=CELLS(1);");
    assert_eq!(list[0].pickup_benefits.items.len(), 0);
    assert_eq!(list[1].pickup_benefits.items.len(), 1);
}

#[test]
fn a_weakness_is_a_part_of_the_thing() {
    let weakness = thing("WEAKNESS.CLASS=B-D; WEAKNESS.HEIGHTS=\"80%:100%\";").weakness;
    assert_eq!(weakness.height, [0.8, 1.0]);
    assert_eq!(weakness.classes.0, 0b1110);
    assert_eq!(error("WEAKNESS.ANGLES=5;"), "Bad angle range: 5");
    let message = "Bad percent range (low > high) : 9%:5%";
    assert_eq!(error("WEAKNESS.HEIGHTS=\"9%:5%\";"), message);
}

#[test]
fn things_are_checked() {
    assert_eq!(thing("MASS=0;").mass, 1.0);
    for (fields, message) in [
        ("MASS=0;", "Bad MASS value 0.000000 in DDF."),
        ("CASTORDER=1;", "Cast object must have CHASE states !"),
        ("RELOAD_SHOTS=0;", "Bad RELOAD_SHOTS value 0 in DDF."),
        ("MODEL_SKIN=10;", "Bad MODEL_SKIN value 10 in DDF (must be 0-9)."),
        ("TEMPLATE=A;", "Bad thing template: 'A'"),
        ("TEMPLATE=B;", "Unknown thing template: 'B'"),
        ("SPECIAL=X;", "DDF_MobjGetSpecial: Unknown special 'X'"),
        ("PICKUP_EFFECT=X(1);", "Unknown/Malformed benefit effect: X"),
        ("PICKUP_EFFECT=SCREEN_EFFECT(30:1);", "SCREEN_EFFECT: bad FX slot #30"),
    ] {
        assert_eq!(error(fields), message);
    }
}
