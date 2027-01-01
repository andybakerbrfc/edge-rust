use edge_core::domain::{Condition, ConditionKind, Weapon};

use crate::domain::benefit::{find_armour, find_keys, find_weapon};
use crate::domain::{
    Scanner, SourceProblem, find_ammo, find_powerup, same_name, starts_with_ignore_case,
};

const TICRATE: f32 = 35.0;

/// `simplecond_names`
const SIMPLE: &[(&str, ConditionKind)] = &[
    ("JUMPING", ConditionKind::Jumping),
    ("CROUCHING", ConditionKind::Crouching),
    ("SWIMMING", ConditionKind::Swimming),
    ("ATTACKING", ConditionKind::Attacking),
    ("RAMPAGING", ConditionKind::Rampaging),
    ("USING", ConditionKind::Using),
    ("ACTION1", ConditionKind::Action1),
    ("ACTION2", ConditionKind::Action2),
    ("WALKING", ConditionKind::Walking),
];

/// Reads a condition such as `NOT_HEALTH(50)` (`DDF_MainParseCondition`).
/// `tolerate` reports a mistake which can be ignored.
///
/// Returns `None' if parsing failed.
pub fn read_condition(
    text: &str,
    weapons: &[Weapon],
    tolerate: &dyn Fn(String) -> Result<(), SourceProblem>,
) -> Result<Option<Condition>, SourceProblem> {
    // do we have matched parentheses ?
    let (full_name, parameter) = match text.split_once('(') {
        Some((name, rest))
            if !name.is_empty() && text.chars().count() >= 4 && rest.ends_with(')') =>
        {
            (name, &rest[..rest.len() - 1])
        }
        None if !text.contains(')') => (text, ""),
        _ => {
            tolerate(format!("Malformed condition string: {text}"))?;
            return Ok(None);
        }
    };
    // check for negation
    let negate = starts_with_ignore_case(full_name.as_bytes(), b"NOT_");
    let name = if negate { &full_name[4..] } else { full_name };
    let amount = Scanner::new(parameter).float().unwrap_or(1.0);

    //  CONDITION TESTERS
    //
    //  These return true if the name matches that particular type of
    //  condition (e.g. "ROCKET" for ammo), and adjusts the condition
    //  accodingly.  Otherwise returns false.
    //
    // In Rust, they are the cases below.
    let ammo = find_ammo(name);
    if ammo == Some(None) {
        tolerate(format!("Illegal ammo in condition: {name}"))?;
    }
    let (kind, amount) = if let Some(Some(ammo)) = ammo {
        (ConditionKind::Ammo(ammo), amount)
    } else if let Some(weapon) = find_weapon(name, weapons) {
        (ConditionKind::Weapon(weapon.name.clone()), 1.0)
    } else if let Some(key) = find_keys(name) {
        (ConditionKind::Key(key), 1.0)
    } else if same_name(name, "HEALTH") {
        (ConditionKind::Health, amount)
    } else if same_name(name, "ARMOUR") {
        (ConditionKind::Armour(None), amount)
    } else if let Some(armour) = find_armour(name) {
        (ConditionKind::Armour(Some(armour)), amount)
    } else if let Some((_, powerup)) = find_powerup(name) {
        let amount = if parameter.is_empty() { 1.0 } else { amount * TICRATE };
        (ConditionKind::Powerup(powerup), amount)
    } else if let Some((_, kind)) = SIMPLE.iter().find(|(simple, _)| same_name(name, simple)) {
        (kind.clone(), 1.0)
    } else {
        tolerate(format!("Unknown/Malformed condition type: {full_name}"))?;
        return Ok(None);
    };
    Ok(Some(Condition { negate, kind, amount }))
}
