//! Unit tests for `src/domain/condition.rs`.

use edge_core::domain::{AmmoKind, ArmourKind, Condition, ConditionKind, Keys, Powerup, Weapon};
use edge_parse::domain::{SourceProblem, read_condition};

fn read(text: &str) -> Option<Condition> {
    read_condition(text, &[Weapon::new("SHOTGUN".to_owned())], &|_| Ok(())).unwrap()
}

/// The first mistake.
fn mistake(text: &str) -> String {
    let fail = |message| {
        Err(SourceProblem { message, source: String::new(), line: 1, entry: None, line_text: None })
    };
    read_condition(text, &[], &fail).unwrap_err().message
}

#[test]
fn a_condition_has_a_kind_and_an_amount() {
    for (text, kind, amount) in [
        ("HEALTH(50)", ConditionKind::Health, 50.0),
        ("HEALTH", ConditionKind::Health, 1.0),
        ("ARMOUR(5)", ConditionKind::Armour(None), 5.0),
        ("BLUE_ARMOUR(5)", ConditionKind::Armour(Some(ArmourKind::Blue)), 5.0),
        ("CELLS(20)", ConditionKind::Ammo(AmmoKind::Cell), 20.0),
        ("REDSKULL", ConditionKind::Key(Keys::RED_SKULL), 1.0),
        ("SHOTGUN", ConditionKind::Weapon("SHOTGUN".to_owned()), 1.0),
        // in tics
        ("POWERUP_JETPACK(2)", ConditionKind::Powerup(Powerup::Jetpack), 70.0),
        ("POWERUP_JETPACK", ConditionKind::Powerup(Powerup::Jetpack), 1.0),
        ("SWIMMING", ConditionKind::Swimming, 1.0),
    ] {
        assert_eq!(read(text), Some(Condition { negate: false, kind, amount }), "{text}");
    }
}

#[test]
fn not_reverses_a_condition() {
    let expected = Condition { negate: true, kind: ConditionKind::Jumping, amount: 1.0 };
    assert_eq!(read("not_JUMPING"), Some(expected));
}

#[test]
fn malformed_conditions_are_mistakes() {
    assert_eq!(mistake("HEALTH(5"), "Malformed condition string: HEALTH(5");
    assert_eq!(mistake("HEALTH)"), "Malformed condition string: HEALTH)");
    assert_eq!(mistake("NOT_FOO"), "Unknown/Malformed condition type: NOT_FOO");
    assert_eq!(mistake("NOAMMO"), "Illegal ammo in condition: NOAMMO");
    assert_eq!(read("FOO"), None);
}
