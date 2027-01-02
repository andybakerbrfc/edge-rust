use crate::domain::flag_set::flag_set;

/// What a player gets or loses, such as by picking something up
/// (`benefit_t`).
#[derive(Clone, Debug, PartialEq)]
pub struct Benefit {
    /// type of benefit (ammo, ammo-limit, weapon, key, health, armour,
    /// or powerup).
    pub kind: BenefitKind,
    /// amount of benefit (e.g. quantity of ammo or health).  For weapons
    /// and keys, this is a boolean value: 1 to give, 0 to ignore.  For
    /// powerups, it is number of seconds the powerup lasts.
    pub amount: f32,
    /// for health, armour and powerups, don't make the new value go
    /// higher than this (if it is already higher, prefer not to pickup
    /// the object).
    pub limit: f32,
}

/// `benefit_type_e`, and its sub-type
#[derive(Clone, Debug, PartialEq)]
pub enum BenefitKind {
    Ammo(AmmoKind),
    AmmoLimit(AmmoKind),
    /// The name of a weapon.
    Weapon(String),
    /// Exactly one key.
    Key(Keys),
    Health,
    Armour(ArmourKind),
    Powerup(Powerup),
}

/// What a player sees after picking something up (`pickup_effect_c`).
#[derive(Clone, Debug, PartialEq)]
pub enum PickupEffect {
    /// The effect is visible as long as the player has the powerup.
    Powerup {
        powerup: Powerup,
        /// which slot to use
        slot: i32,
    },
    Screen {
        /// which slot to use
        slot: i32,
        /// how long for the effect to last (in seconds).
        time: f32,
    },
    /// The name of a weapon, or `None` if it does not exist.
    SwitchWeapon(Option<String>),
    KeepPowerup(Powerup),
}

/// Ammunition types defined (`ammotype_e`).
///
/// `AM_NoAmmo` is an `Option` in Rust.  `AM_DontCare` is only used for
/// P_SelectNewWeapon().
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AmmoKind {
    /// Pistol / chaingun ammo.
    Bullet,
    /// Shotgun / double barreled shotgun.
    Shell,
    /// Missile launcher.
    Rocket,
    /// Plasma rifle, BFG.
    Cell,
    // New ammo types
    Pellet,
    Nail,
    Grenade,
    Gas,
    Ammo9,
    Ammo10,
    Ammo11,
    Ammo12,
    Ammo13,
    Ammo14,
    Ammo15,
    Ammo16,
}

impl AmmoKind {
    /// How many there are (`NUMAMMO`).
    pub const COUNT: usize = 16;

    pub const ALL: [AmmoKind; AmmoKind::COUNT] = [
        AmmoKind::Bullet,
        AmmoKind::Shell,
        AmmoKind::Rocket,
        AmmoKind::Cell,
        AmmoKind::Pellet,
        AmmoKind::Nail,
        AmmoKind::Grenade,
        AmmoKind::Gas,
        AmmoKind::Ammo9,
        AmmoKind::Ammo10,
        AmmoKind::Ammo11,
        AmmoKind::Ammo12,
        AmmoKind::Ammo13,
        AmmoKind::Ammo14,
        AmmoKind::Ammo15,
        AmmoKind::Ammo16,
    ];
}

/// `armour_type_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArmourKind {
    /// weak armour, saves 33% of damage
    Green,
    /// better armour, saves 50% of damage
    Blue,
    /// -AJA- 2007/08/22: another one, saves 66% of damage  (not in Doom)
    Purple,
    /// good armour, saves 75% of damage  (not in Doom)
    Yellow,
    /// the best armour, saves 90% of damage  (not in Doom)
    Red,
}

impl ArmourKind {
    /// How many there are (`NUMARMOUR`).
    pub const COUNT: usize = 5;

    pub const ALL: [ArmourKind; ArmourKind::COUNT] = [
        ArmourKind::Green,
        ArmourKind::Blue,
        ArmourKind::Purple,
        ArmourKind::Yellow,
        ArmourKind::Red,
    ];
}

/// Power up artifacts (`power_type_e`).
///
/// -MH- 1998/06/17  Jet Pack Added
/// -ACB- 1998/07/15 NightVision Added
///
/// C++ has 16 numbers for them, and uses 9:
///
/// -AJA- Note: Savegame code relies on NUMPOWERS == 16.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Powerup {
    Invulnerable,
    Berserk,
    PartInvisible,
    AcidSuit,
    AllMap,
    Infrared,
    // extra powerups (not in Doom)
    /// -MH- 1998/06/18  jetpack "fuel" counter
    Jetpack,
    NightVision,
    Scuba,
    /// No player ever has this one.  It is only used by mistake, see number 17 in
    /// `docs/observed-bugs.md`.
    Unused9,
}

impl Powerup {
    /// The size of a list with all powerups (`NUMPOWERS`).  Scripts can ask for
    /// those without a name.
    pub const COUNT: usize = 16;

    /// Those with a name.  No player ever has another one.
    pub const ALL: [Powerup; 10] = [
        Powerup::Invulnerable,
        Powerup::Berserk,
        Powerup::PartInvisible,
        Powerup::AcidSuit,
        Powerup::AllMap,
        Powerup::Infrared,
        Powerup::Jetpack,
        Powerup::NightVision,
        Powerup::Scuba,
        Powerup::Unused9,
    ];
}

flag_set! {
    /// Security type: requires certain key (`keys_e`)
    Keys {
        // keep card/skull together, for easy SKCK check
        BLUE_CARD = 1 << 0;
        YELLOW_CARD = 1 << 1;
        RED_CARD = 1 << 2;
        GREEN_CARD = 1 << 3;
        BLUE_SKULL = 1 << 4;
        YELLOW_SKULL = 1 << 5;
        RED_SKULL = 1 << 6;
        GREEN_SKULL = 1 << 7;
        // -AJA- 2001/06/30: ten new keys (these + Green ones)
        GOLD_KEY = 1 << 8;
        SILVER_KEY = 1 << 9;
        BRASS_KEY = 1 << 10;
        COPPER_KEY = 1 << 11;
        STEEL_KEY = 1 << 12;
        WOODEN_KEY = 1 << 13;
        FIRE_KEY = 1 << 14;
        WATER_KEY = 1 << 15;
        /// this is a special flag value that indicates that _all_ of the
        /// keys in the bitfield must be held.  Normally we require _any_ of
        /// the keys in the bitfield to be held.
        STRICTLY_ALL = 1 << 16;
        /// Boom compatibility: don't care if card or skull
        BOOM_CARD_OR_SKULL = 1 << 17;
        CARDS = 0x000F;
        SKULLS = 0x00F0;
        /// mask of actual key bits
        MASK = 0xFFFF;
    }
}
