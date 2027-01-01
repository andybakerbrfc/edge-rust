//! Unit tests for `src/service/attack_target.rs`.

use edge_core::domain::{Attack, AttackFlags, AttackStyle, ClassSet, StateId, ThingType};
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

fn attacks(text: &str) -> Vec<Attack> {
    load(&[(DefKind::Attacks, text)]).attacks
}

fn class(letter: u8) -> ClassSet {
    let mut class = ClassSet::EMPTY;
    class.insert_range(letter, letter);
    class
}

#[test]
fn an_attack_only_has_a_thing_if_it_has_fields_of_things() {
    let list = attacks(
        "[A] ATTACKTYPE=SHOT; DAMAGE.VAL=5;
        [B] ATTACKTYPE=PROJECTILE; SPEED=20; STATES(IDLE)=BALL:A:1:BRIGHT:NOTHING;",
    );
    assert_eq!(list[0].thing, None);
    let thing = list[1].thing.as_ref().unwrap();
    assert_eq!((thing.name.as_str(), thing.number), ("atk:B", ThingType::ATTACK_NUMBER));
    assert_eq!((thing.speed, thing.idle_state), (20.0, Some(StateId(0))));
}

#[test]
fn the_class_depends_on_the_style() {
    let list = attacks(
        "[A] ATTACKTYPE=SHOT; [B] ATTACKTYPE=CLOSECOMBAT; [C] SPEED=1; [D] ATTACK_CLASS=X;",
    );
    let found: Vec<ClassSet> = list.iter().map(|attack| attack.class).collect();
    assert_eq!(found, [class(b'B'), class(b'C'), class(b'M'), class(b'X')]);
}

#[test]
fn a_template_also_copies_the_thing() {
    let list = attacks("[A] SPEED=5; PUFF=SMOKE; [B] TEMPLATE=A; RADIUS=3;");
    let (first, second) = (list[0].thing.as_ref().unwrap(), list[1].thing.as_ref().unwrap());
    assert_eq!((second.name.as_str(), second.speed, second.radius), ("atk:B", 5.0, 3.0));
    assert_eq!((first.name.as_str(), first.radius), ("atk:A", 0.0));
    assert_eq!(list[1].puff, "SMOKE");
}

#[test]
fn old_fields_still_work() {
    let attack = &attacks("[PLAYER_PUNCH] DAMAGE_RANGE=2; DAMAGE_MULTI=10;")[0];
    assert_eq!((attack.damage.nominal, attack.damage.linear_max), (2.0, 20.0));
    assert_eq!(attack.berserk_multiply, 10.0);
}

#[test]
fn wrong_names_are_mistakes() {
    let text = "[A] ATTACKTYPE=X; ATTACK_SPECIAL=FORCE_AIM,NO_TARGET;";
    let attack = &attacks(text)[0];
    assert_eq!(attack.style, AttackStyle::Shot);
    assert_eq!(attack.flags, AttackFlags::FORCE_AIM.and(AttackFlags::NO_TARGET));
    let error = apply_error(DefKind::Attacks, text);
    assert_eq!(error, "DDF_AtkGetType: No such attack type 'X'");
    let error = apply_error(DefKind::Attacks, "[A] FOO=X;");
    assert_eq!(error, "Unknown thing/attack command: FOO");
}
