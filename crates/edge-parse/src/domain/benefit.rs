use edge_core::domain::{AmmoKind, ArmourKind, Benefit, BenefitKind, Keys, Powerup, Weapon};

use crate::domain::numbers::skip_space;
use crate::domain::{Scanner, SourceProblem, find_choice, same_name};

/// `ammo_types`.  `None` is `NOAMMO`.
const AMMO: &[(&str, Option<AmmoKind>)] = &[
    ("NOAMMO", None),
    ("BULLETS", Some(AmmoKind::Bullet)),
    ("SHELLS", Some(AmmoKind::Shell)),
    ("ROCKETS", Some(AmmoKind::Rocket)),
    ("CELLS", Some(AmmoKind::Cell)),
    ("PELLETS", Some(AmmoKind::Pellet)),
    ("NAILS", Some(AmmoKind::Nail)),
    ("GRENADES", Some(AmmoKind::Grenade)),
    ("GAS", Some(AmmoKind::Gas)),
    ("AMMO1", Some(AmmoKind::Bullet)),
    ("AMMO2", Some(AmmoKind::Shell)),
    ("AMMO3", Some(AmmoKind::Rocket)),
    ("AMMO4", Some(AmmoKind::Cell)),
    ("AMMO5", Some(AmmoKind::Pellet)),
    ("AMMO6", Some(AmmoKind::Nail)),
    ("AMMO7", Some(AmmoKind::Grenade)),
    ("AMMO8", Some(AmmoKind::Gas)),
    ("AMMO9", Some(AmmoKind::Ammo9)),
    ("AMMO10", Some(AmmoKind::Ammo10)),
    ("AMMO11", Some(AmmoKind::Ammo11)),
    ("AMMO12", Some(AmmoKind::Ammo12)),
    ("AMMO13", Some(AmmoKind::Ammo13)),
    ("AMMO14", Some(AmmoKind::Ammo14)),
    ("AMMO15", Some(AmmoKind::Ammo15)),
    ("AMMO16", Some(AmmoKind::Ammo16)),
];

/// `keytype_names`
const KEYS: &[(&str, Keys)] = &[
    ("BLUECARD", Keys::BLUE_CARD),
    ("YELLOWCARD", Keys::YELLOW_CARD),
    ("REDCARD", Keys::RED_CARD),
    ("GREENCARD", Keys::GREEN_CARD),
    ("BLUESKULL", Keys::BLUE_SKULL),
    ("YELLOWSKULL", Keys::YELLOW_SKULL),
    ("REDSKULL", Keys::RED_SKULL),
    ("GREENSKULL", Keys::GREEN_SKULL),
    ("GOLD_KEY", Keys::GOLD_KEY),
    ("SILVER_KEY", Keys::SILVER_KEY),
    ("BRASS_KEY", Keys::BRASS_KEY),
    ("COPPER_KEY", Keys::COPPER_KEY),
    ("STEEL_KEY", Keys::STEEL_KEY),
    ("WOODEN_KEY", Keys::WOODEN_KEY),
    ("FIRE_KEY", Keys::FIRE_KEY),
    ("WATER_KEY", Keys::WATER_KEY),
    // -AJA- compatibility (this way is the easiest)
    ("KEY_BLUECARD", Keys::BLUE_CARD),
    ("KEY_YELLOWCARD", Keys::YELLOW_CARD),
    ("KEY_REDCARD", Keys::RED_CARD),
    ("KEY_GREENCARD", Keys::GREEN_CARD),
    ("KEY_BLUESKULL", Keys::BLUE_SKULL),
    ("KEY_YELLOWSKULL", Keys::YELLOW_SKULL),
    ("KEY_REDSKULL", Keys::RED_SKULL),
    ("KEY_GREENSKULL", Keys::GREEN_SKULL),
];

/// `armourtype_names`
const ARMOUR: &[(&str, ArmourKind)] = &[
    ("GREEN_ARMOUR", ArmourKind::Green),
    ("BLUE_ARMOUR", ArmourKind::Blue),
    ("PURPLE_ARMOUR", ArmourKind::Purple),
    ("YELLOW_ARMOUR", ArmourKind::Yellow),
    ("RED_ARMOUR", ArmourKind::Red),
];

/// `powertype_names`
const POWERUPS: &[(&str, Powerup)] = &[
    ("POWERUP_INVULNERABLE", Powerup::Invulnerable),
    ("POWERUP_BARE_BERSERK", Powerup::Berserk),
    ("POWERUP_BERSERK", Powerup::Berserk),
    ("POWERUP_PARTINVIS", Powerup::PartInvisible),
    ("POWERUP_ACIDSUIT", Powerup::AcidSuit),
    ("POWERUP_AUTOMAP", Powerup::AllMap),
    ("POWERUP_LIGHTGOGGLES", Powerup::Infrared),
    ("POWERUP_JETPACK", Powerup::Jetpack),
    ("POWERUP_NIGHTVISION", Powerup::NightVision),
    ("POWERUP_SCUBA", Powerup::Scuba),
];

/// Reports a mistake which can be ignored.  The result is an error if it cannot.
type Tolerate<'a> = dyn Fn(String) -> Result<(), SourceProblem> + 'a;

/// The kind of ammunition with this name.  The inner value is `None` for `NOAMMO`.
pub fn find_ammo(text: &str) -> Option<Option<AmmoKind>> {
    find_choice(text, AMMO)
}

/// The powerup with this name, and the position of the name in the list of names.
pub fn find_powerup(text: &str) -> Option<(usize, Powerup)> {
    let found = POWERUPS.iter().position(|(name, _)| same_name(text, name))?;
    Some((found, POWERUPS[found].1))
}

pub(crate) fn find_keys(text: &str) -> Option<Keys> {
    find_choice(text, KEYS)
}

pub(crate) fn find_armour(text: &str) -> Option<ArmourKind> {
    find_choice(text, ARMOUR)
}

pub(crate) fn find_weapon<'a>(text: &str, weapons: &'a [Weapon]) -> Option<&'a Weapon> {
    weapons.iter().find(|weapon| same_name(&weapon.name, text))
}

/// The parts of a string like "HEALTH(20:100)".
#[derive(Clone, Debug, PartialEq)]
pub struct BenefitText<'a> {
    pub name: &'a str,
    pub value: Option<f32>,
    pub limit: Option<f32>,
    /// What is in the brackets if it does not start with a number.
    pub parameter: &'a str,
}

impl BenefitText<'_> {
    /// Parses a string like "HEALTH(20:100)" (`ParseBenefitString`).  Returns
    /// `None` after a mistake.  If the numbers cannot be parsed, then they are
    /// `None` and the parameter contains the stuff in brackets.
    ///
    /// FIXME: this interface is fucked.
    ///
    /// In C++, it returned the number of number parameters, and the values in
    /// buffers.
    pub fn read<'a>(
        text: &'a str,
        tolerate: &Tolerate,
    ) -> Result<Option<BenefitText<'a>>, SourceProblem> {
        let Some((name, rest)) = text.split_once('(') else {
            return Ok(Some(BenefitText { name: text, value: None, limit: None, parameter: "" }));
        };
        // do we have matched parentheses ?
        let Some(parameter) = rest.strip_suffix(')').filter(|_| text.chars().count() >= 4) else {
            tolerate(format!("Malformed benefit string: {text}"))?;
            return Ok(None);
        };
        if skip_space(parameter).is_empty() {
            tolerate(format!("Bad value in benefit string: {text}"))?;
            return Ok(None);
        }
        let mut scanner = Scanner::new(parameter);
        let value = scanner.float();
        let limit = scanner.character(':').float();
        let parameter = if value.is_some() { "" } else { parameter };
        Ok(Some(BenefitText { name, value, limit, parameter }))
    }
}

/// What [`read_benefit`] found.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadBenefit {
    pub benefit: Benefit,
    /// The player also switches to the weapon `FIST`, and keeps the powerup if they
    /// stay with it.
    pub needs_fist: bool,
}

/// Parse a single benefit (`DDF_MobjGetBenefit`).  Returns `None` if it is
/// malformed.
pub fn read_benefit(
    text: &str,
    weapons: &[Weapon],
    tolerate: &Tolerate,
) -> Result<Option<ReadBenefit>, SourceProblem> {
    let Some(text) = BenefitText::read(text, tolerate)? else {
        return Ok(None);
    };
    //  BENEFIT TESTERS
    //
    //  These return true if the name matches that particular type of
    //  benefit (e.g. "ROCKET" for ammo), and then adjusts the benefit
    //  according to how many number values there were.  Otherwise returns
    //  false.
    //
    // In Rust, they return the benefit or `None`.
    let mut found = try_ammo(&text, tolerate)?;
    if found.is_none() {
        found = try_ammo_limit(&text, tolerate)?;
    }
    if found.is_none() {
        found = try_weapon(&text, weapons, tolerate)?;
    }
    if found.is_none() {
        found = try_key(&text, tolerate)?;
    }
    if found.is_none() {
        found = try_health(&text, tolerate)?;
    }
    if found.is_none() {
        found = try_armour(&text, tolerate)?;
    }
    if found.is_none() {
        found = try_powerup(&text);
    }
    let Some(benefit) = found else {
        tolerate(format!("Unknown/Malformed benefit type: {}", text.name))?;
        return Ok(None);
    };
    // -AJA- backwards compatibility (need Fist for Berserk)
    let needs_fist = benefit.kind == BenefitKind::Powerup(Powerup::Berserk)
        && same_name(text.name, "POWERUP_BERSERK");
    Ok(Some(ReadBenefit { benefit, needs_fist }))
}

/// `BenefitTryAmmo`
fn try_ammo(text: &BenefitText, tolerate: &Tolerate) -> Result<Option<Benefit>, SourceProblem> {
    let Some(ammo) = find_ammo(text.name) else {
        return Ok(None);
    };
    let Some(ammo) = ammo else {
        tolerate(format!("Illegal ammo benefit: {}", text.name))?;
        return Ok(None);
    };
    let Some(amount) = text.value else {
        tolerate("Ammo benefit used, but amount is missing.".to_owned())?;
        return Ok(None);
    };
    let limit = text.limit.unwrap_or(amount);
    Ok(Some(Benefit { kind: BenefitKind::Ammo(ammo), amount, limit }))
}

/// `BenefitTryAmmoLimit`
fn try_ammo_limit(
    text: &BenefitText,
    tolerate: &Tolerate,
) -> Result<Option<Benefit>, SourceProblem> {
    // check for ".LIMIT" prefix
    let Some((end, _)) = text.name.char_indices().rev().nth(5).filter(|&(end, _)| end > 0) else {
        return Ok(None);
    };
    let (name, suffix) = text.name.split_at(end);
    let Some(ammo) = find_ammo(name).filter(|_| same_name(suffix, ".LIMIT")) else {
        return Ok(None);
    };
    let Some(ammo) = ammo else {
        tolerate(format!("Illegal ammolimit benefit: {}", text.name))?;
        return Ok(None);
    };
    let Some(amount) = text.value else {
        tolerate("AmmoLimit benefit used, but amount is missing.".to_owned())?;
        return Ok(None);
    };
    if text.limit.is_some() {
        tolerate("AmmoLimit benefit cannot have a limit value.".to_owned())?;
        return Ok(None);
    }
    Ok(Some(Benefit { kind: BenefitKind::AmmoLimit(ammo), amount, limit: 0.0 }))
}

/// `BenefitTryWeapon`
fn try_weapon(
    text: &BenefitText,
    weapons: &[Weapon],
    tolerate: &Tolerate,
) -> Result<Option<Benefit>, SourceProblem> {
    match find_weapon(text.name, weapons) {
        Some(weapon) => give_or_not(BenefitKind::Weapon(weapon.name.clone()), text, tolerate),
        None => Ok(None),
    }
}

/// `BenefitTryKey`
fn try_key(text: &BenefitText, tolerate: &Tolerate) -> Result<Option<Benefit>, SourceProblem> {
    match find_keys(text.name) {
        Some(key) => give_or_not(BenefitKind::Key(key), text, tolerate),
        None => Ok(None),
    }
}

/// A weapon or key, whose amount is 0 or 1.
fn give_or_not(
    kind: BenefitKind,
    text: &BenefitText,
    tolerate: &Tolerate,
) -> Result<Option<Benefit>, SourceProblem> {
    let name = if matches!(kind, BenefitKind::Key(_)) { "Key" } else { "Weapon" };
    let amount = text.value.unwrap_or(1.0);
    if amount != 0.0 && amount != 1.0 {
        tolerate(format!("{name} benefit used, bad amount value: {amount:.1}"))?;
        return Ok(None);
    }
    if text.limit.is_some() {
        tolerate(format!("{name} benefit cannot have a limit value."))?;
        return Ok(None);
    }
    Ok(Some(Benefit { kind, amount, limit: 1.0 }))
}

/// `BenefitTryHealth`
fn try_health(text: &BenefitText, tolerate: &Tolerate) -> Result<Option<Benefit>, SourceProblem> {
    if !same_name(text.name, "HEALTH") {
        return Ok(None);
    }
    let Some(amount) = text.value else {
        tolerate("Health benefit used, but amount is missing.".to_owned())?;
        return Ok(None);
    };
    let limit = text.limit.unwrap_or(100.0);
    Ok(Some(Benefit { kind: BenefitKind::Health, amount, limit }))
}

/// `BenefitTryArmour`
fn try_armour(text: &BenefitText, tolerate: &Tolerate) -> Result<Option<Benefit>, SourceProblem> {
    let Some(armour) = find_armour(text.name) else {
        return Ok(None);
    };
    let Some(amount) = text.value else {
        tolerate("Armour benefit used, but amount is missing.".to_owned())?;
        return Ok(None);
    };
    let limit = text.limit.unwrap_or(if armour == ArmourKind::Green { 100.0 } else { 200.0 });
    Ok(Some(Benefit { kind: BenefitKind::Armour(armour), amount, limit }))
}

/// `BenefitTryPowerup`
fn try_powerup(text: &BenefitText) -> Option<Benefit> {
    let (_, powerup) = find_powerup(text.name)?;
    Some(Benefit {
        kind: BenefitKind::Powerup(powerup),
        amount: text.value.unwrap_or(999999.0),
        limit: text.limit.unwrap_or(999999.0),
    })
}
