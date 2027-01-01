//! Unit tests for `src/domain/benefit.rs`.

use std::cell::RefCell;

use edge_core::domain::{AmmoKind, ArmourKind, BenefitKind, Keys, Powerup, Weapon};
use edge_parse::domain::{BenefitText, find_powerup, read_benefit};

/// The benefit and the warnings.
fn read(text: &str) -> (Option<(BenefitKind, f32, f32)>, Vec<String>) {
    let weapons = [Weapon::new("SHOT_GUN".to_owned())];
    let warnings = RefCell::new(Vec::new());
    let tolerate = |message| {
        warnings.borrow_mut().push(message);
        Ok(())
    };
    let read = read_benefit(text, &weapons, &tolerate).unwrap();
    let benefit = read.map(|read| read.benefit);
    (benefit.map(|found| (found.kind, found.amount, found.limit)), warnings.into_inner())
}

fn benefit(text: &str) -> (BenefitKind, f32, f32) {
    let (benefit, warnings) = read(text);
    assert!(warnings.is_empty(), "{warnings:?}");
    benefit.unwrap()
}

#[test]
fn each_kind_has_its_own_limit() {
    let weapon = BenefitKind::Weapon("SHOT_GUN".to_owned());
    for (text, expected) in [
        ("ROCKETS(5)", (BenefitKind::Ammo(AmmoKind::Rocket), 5.0, 5.0)),
        ("AMMO3(5:50)", (BenefitKind::Ammo(AmmoKind::Rocket), 5.0, 50.0)),
        ("CELLS.LIMIT(600)", (BenefitKind::AmmoLimit(AmmoKind::Cell), 600.0, 0.0)),
        ("shotgun", (weapon, 1.0, 1.0)),
        ("KEY_BLUECARD", (BenefitKind::Key(Keys::BLUE_CARD), 1.0, 1.0)),
        ("HEALTH(10)", (BenefitKind::Health, 10.0, 100.0)),
        ("HEALTH( 1 : 200 )", (BenefitKind::Health, 1.0, 200.0)),
        ("GREEN_ARMOUR(1)", (BenefitKind::Armour(ArmourKind::Green), 1.0, 100.0)),
        ("RED_ARMOUR(1)", (BenefitKind::Armour(ArmourKind::Red), 1.0, 200.0)),
        ("POWERUP_SCUBA(5)", (BenefitKind::Powerup(Powerup::Scuba), 5.0, 999999.0)),
    ] {
        assert_eq!(benefit(text), expected, "{text}");
    }
}

#[test]
fn a_malformed_benefit_is_ignored_with_a_warning() {
    for (text, warning) in [
        ("HEALTH(5", "Malformed benefit string: HEALTH(5"),
        ("HEALTH( )", "Bad value in benefit string: HEALTH( )"),
        ("FOO(5)", "Unknown/Malformed benefit type: FOO"),
        ("HEALTH", "Health benefit used, but amount is missing."),
        ("BULLETS", "Ammo benefit used, but amount is missing."),
        ("NOAMMO(1)", "Illegal ammo benefit: NOAMMO"),
        ("SHELLS.LIMIT(1:2)", "AmmoLimit benefit cannot have a limit value."),
        ("GOLD_KEY(2)", "Key benefit used, bad amount value: 2.0"),
        ("SHOTGUN(1:1)", "Weapon benefit cannot have a limit value."),
    ] {
        let (benefit, warnings) = read(text);
        assert_eq!((benefit, warnings[0].as_str()), (None, warning));
    }
}

#[test]
fn only_one_name_of_the_berserk_powerup_needs_the_fist() {
    let needs_fist = |text| read_benefit(text, &[], &|_| Ok(())).unwrap().unwrap().needs_fist;
    assert!(needs_fist("POWERUP_BERSERK(60)"));
    assert!(!needs_fist("POWERUP_BARE_BERSERK(60)"));
}

#[test]
fn a_parameter_can_be_a_word() {
    let text = BenefitText::read("KEEP_POWERUP(BERSERK)", &|_| Ok(())).unwrap().unwrap();
    assert_eq!((text.name, text.value, text.parameter), ("KEEP_POWERUP", None, "BERSERK"));
}

#[test]
fn powerups_are_found_with_their_position() {
    assert_eq!(find_powerup("POWERUP_PARTINVIS"), Some((3, Powerup::PartInvisible)));
    assert_eq!(find_powerup("FOO"), None);
}
