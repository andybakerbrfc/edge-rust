use crate::domain::{AmmoKind, ArmourKind, Keys, Powerup};

/// Something which must be true for a player (`condition_check_t`).
#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    /// negate the condition
    pub negate: bool,
    /// condition typing. -ACB- 2003/05/15: Made an integer to hold condition_check_type_e enumeration
    ///
    /// In Rust, it is an enumeration again.
    pub kind: ConditionKind,
    /// required amount of health, armour or ammo,   Not used for
    /// weapon, key, powerup, jumping, crouching, etc.
    ///
    /// For a powerup, it is the time in tics for which it must still last.
    pub amount: f32,
}

/// `condition_check_type_e`, and its sub-type
///
/// -ACB- 2003/05/15: Made enum external to structure, caused different issues with gcc and VC.NET compile
///
/// `COND_NONE` is not needed in Rust.
#[derive(Clone, Debug, PartialEq)]
pub enum ConditionKind {
    /// object must have health
    Health,
    /// player must have armour.  `None` for all kinds together
    /// (`ARMOUR_Total`).
    ///
    /// -AJA- used for conditions
    Armour(Option<ArmourKind>),
    /// player must have a key
    Key(Keys),
    /// player must have a weapon with this name
    Weapon(String),
    /// player must have a powerup
    Powerup(Powerup),
    /// player must have ammo
    Ammo(AmmoKind),
    /// player must be jumping
    Jumping,
    /// player must be crouching
    Crouching,
    /// object must be swimming (i.e. in water)
    Swimming,
    /// player must be attacking (holding fire down)
    Attacking,
    /// player must be rampaging (holding fire a long time)
    Rampaging,
    /// player must be using (holding space down)
    Using,
    /// player must be pressing an Action key
    Action1,
    Action2,
    /// player must be walking
    Walking,
}
