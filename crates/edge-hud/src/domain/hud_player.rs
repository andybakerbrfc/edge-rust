use edge_core::domain::{Angle, Definitions, HeldWeapon, PlayerActions, PlayerAppearance, Powerup};
use edge_parse::domain::same_name;

use crate::domain::HudObject;

const TICRATE: f32 = 35.0;

/// What the status bar knows of a player.
///
/// The methods are functions which its scripts can call.  Their numbers for armour,
/// ammo, keys and powerups start at 1.  The result is `None` if there is no such
/// number, which is an error in the script.
///
/// Functions which only return a field or one of the [`PlayerActions`] have no method.
#[derive(Clone, Debug, PartialEq)]
pub struct HudPlayer {
    /// The values which the simulation has too.
    pub appearance: PlayerAppearance,
    /// The player's own map object.  `None` outside of a level.
    pub body: Option<HudObject>,
    /// Who has hurt the player.  `None` for floors and ceilings, and after the
    /// simulation has forgotten a removed object.
    pub attacker: Option<HudObject>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttackerRelation {
    /// getting hurt because of your own damn stupidity
    Oneself,
    Friend,
    Enemy,
}

impl HudPlayer {
    /// An action that the player is doing now, such as `player.is_swimming`.
    pub fn is(&self, action: PlayerActions) -> bool {
        self.appearance.actions.contains(action)
    }

    /// `player.on_ground`
    pub fn is_on_ground(&self) -> bool {
        self.body.is_some_and(|body| body.position.z <= body.floor)
    }

    /// `player.is_crouching`
    pub fn is_crouching(&self) -> bool {
        self.body.is_some_and(|body| body.is_crouching)
    }

    /// `None` if it was not another object, such as a floor.
    pub fn attacker_relation(&self) -> Option<AttackerRelation> {
        let attacker = self.attacker?;
        Some(match self.body {
            Some(_) if self.appearance.mobj == self.appearance.attacker => {
                AttackerRelation::Oneself
            }
            Some(body) if body.side.0 & attacker.side.0 != 0 => AttackerRelation::Friend,
            _ => AttackerRelation::Enemy,
        })
    }

    /// `player.get_angle`, in degrees
    pub fn angle(&self) -> f32 {
        self.body.map_or(0.0, |body| body.angle.to_degrees())
    }

    /// `player.get_mlook`, in degrees.  It is negative when looking down.
    pub fn vertical_angle(&self) -> f32 {
        let value = self.body.map_or(0.0, |body| body.vertical_angle.to_degrees());
        if value > 180.0 { value - 360.0 } else { value }
    }

    /// `player.health`, in percent
    pub fn health(&self, definitions: &Definitions) -> f32 {
        let Some(body) = self.body else { return 0.0 };
        let normal = definitions.things[body.thing_type.0].spawn_health;
        rounded_up(self.appearance.health * 100.0 / normal)
    }

    /// `player.armor`
    pub fn armour(&self, kind: usize) -> Option<f32> {
        self.appearance.armours.get(kind.checked_sub(1)?).copied().map(rounded_up)
    }

    /// `player.total_armor`
    pub fn total_armour(&self) -> f32 {
        rounded_up(self.appearance.total_armour)
    }

    /// `player.air_in_lungs`, in percent
    pub fn air_in_lungs(&self, definitions: &Definitions) -> f32 {
        let Some(body) = self.body else { return 0.0 };
        if self.appearance.air_in_lungs <= 0 {
            return 0.0;
        }
        let capacity = definitions.things[body.thing_type.0].lung_capacity;
        (self.appearance.air_in_lungs as f32 * 100.0 / capacity as f32).clamp(0.0, 100.0)
    }

    /// `player.has_key`
    pub fn has_key(&self, key: usize) -> Option<bool> {
        (1..=16).contains(&key).then(|| self.appearance.keys.bits() & (1 << (key - 1)) != 0)
    }

    /// `player.has_power`
    pub fn has_power(&self, power: usize) -> Option<bool> {
        let power = power.checked_sub(1)?;
        let left = *self.appearance.powers.get(power)?;
        // special check for GOD mode
        let god = power == Powerup::Invulnerable as usize && self.is(PlayerActions::GOD_MODE);
        Some(left > 0.0 || god)
    }

    /// `player.power_left`, in seconds.  It is negative if the powerup lasts until the
    /// end of the level.
    pub fn power_left(&self, power: usize) -> Option<f32> {
        let left = *self.appearance.powers.get(power.checked_sub(1)?)?;
        Some(if left > 0.0 { left / TICRATE } else { left })
    }

    /// `player.cur_weapon_slot`: the key of the weapon in the hands, or -1
    pub fn current_weapon_slot(&self, definitions: &Definitions) -> i32 {
        self.appearance.held_weapon().map_or(-1, |held| definitions.weapons[held.weapon.0].bind_key)
    }

    /// `player.has_weapon`
    pub fn has_weapon(&self, name: &str, definitions: &Definitions) -> bool {
        self.appearance.weapons.iter().flatten().any(|held| {
            held.owned
                && !held.removing
                && same_name(name, &definitions.weapons[held.weapon.0].name)
        })
    }

    /// `player.cur_weapon`
    pub fn current_weapon<'a>(&self, definitions: &'a Definitions) -> &'a str {
        if self.is(PlayerActions::CHANGING_WEAPON) {
            return "change";
        }
        let held = self.appearance.held_weapon();
        held.map_or("none", |held| &definitions.weapons[held.weapon.0].name)
    }

    /// `player.ammo`
    pub fn ammo(&self, kind: usize) -> Option<i32> {
        Some(self.appearance.ammo.get(kind.checked_sub(1)?)?.amount)
    }

    /// `player.ammomax`
    pub fn ammo_limit(&self, kind: usize) -> Option<i32> {
        Some(self.appearance.ammo.get(kind.checked_sub(1)?)?.limit)
    }

    /// `player.main_ammo`: how much the first attack of the weapon can use.  The
    /// result is 0 if it needs no ammo.
    pub fn main_ammo(&self, definitions: &Definitions) -> i32 {
        let Some(held) = self.appearance.held_weapon() else { return 0 };
        let weapon = &definitions.weapons[held.weapon.0];
        let attack = &weapon.attacks[0];
        let Some(ammo) = attack.ammo else { return 0 };
        if weapon.show_clip {
            assert!(attack.ammo_per_shot > 0);
            return held.clips[0] / attack.ammo_per_shot;
        }
        let clip = if attack.clip_size > 0 { held.clips[0] } else { 0 };
        self.appearance.ammo[ammo as usize].amount + clip
    }

    /// `player.ammo_type`: 0 if the attack needs no ammo.  `attack` is 1 or 2.
    pub fn ammo_type(&self, attack: usize, definitions: &Definitions) -> Option<usize> {
        self.of_attack(attack, |held, attack| {
            definitions.weapons[held.weapon.0].attacks[attack].ammo.map_or(0, |a| a as usize + 1)
        })
    }

    /// `player.ammo_pershot`
    pub fn ammo_per_shot(&self, attack: usize, definitions: &Definitions) -> Option<i32> {
        self.of_attack(attack, |held, attack| {
            definitions.weapons[held.weapon.0].attacks[attack].ammo_per_shot
        })
    }

    /// `player.clip_ammo`
    pub fn clip_ammo(&self, attack: usize) -> Option<i32> {
        self.of_attack(attack, |held, attack| held.clips[attack])
    }

    /// `player.clip_size`
    pub fn clip_size(&self, attack: usize, definitions: &Definitions) -> Option<i32> {
        self.of_attack(attack, |held, attack| {
            definitions.weapons[held.weapon.0].attacks[attack].clip_size
        })
    }

    /// `player.clip_is_shared`
    pub fn clip_is_shared(&self, definitions: &Definitions) -> bool {
        let held = self.appearance.held_weapon();
        held.is_some_and(|held| definitions.weapons[held.weapon.0].shared_clip)
    }

    /// `player.hurt_by`
    pub fn hurt_by(&self) -> &'static str {
        if self.appearance.damage_count <= 0 {
            return "";
        }
        match self.attacker_relation() {
            // getting hurt because of your own damn stupidity
            Some(AttackerRelation::Oneself) => "self",
            Some(AttackerRelation::Friend) => "friend",
            Some(AttackerRelation::Enemy) => "enemy",
            None => "other",
        }
    }

    /// `player.hurt_mon`: the name of the thing which has hurt the player
    pub fn hurt_by_thing<'a>(&self, definitions: &'a Definitions) -> &'a str {
        match self.attacker {
            Some(attacker)
                if self.appearance.damage_count > 0
                    && self.attacker_relation() != Some(AttackerRelation::Oneself) =>
            {
                &definitions.things[attacker.thing_type.0].name
            }
            _ => "",
        }
    }

    /// `player.hurt_dir`: -1 if the attacker is to the left, 1 to the right, or 0
    pub fn hurt_direction(&self) -> i32 {
        const EIGHTH: u32 = Angle::QUARTER.0 / 2;
        let (Some(direction), Some(body)) = (self.direction_of_attacker(), self.body) else {
            return 0;
        };
        match direction.0.wrapping_sub(body.angle.0) {
            // ANG45 to ANG135
            difference if (EIGHTH..=EIGHTH * 3).contains(&difference) => -1,
            // ANG225 to ANG315
            difference if (EIGHTH * 5..=EIGHTH * 7).contains(&difference) => 1,
            _ => 0,
        }
    }

    /// `player.hurt_angle`: the direction of the attacker on the map, in degrees
    pub fn hurt_angle(&self) -> f32 {
        self.direction_of_attacker().map_or(0.0, Angle::to_degrees)
    }

    fn direction_of_attacker(&self) -> Option<Angle> {
        let attacker = self.attacker?;
        if self.attacker_relation() == Some(AttackerRelation::Oneself) {
            return None;
        }
        let (from, to) = (self.body?.position, attacker.position);
        Some(Angle::between(from.x, from.y, to.x, to.y))
    }

    /// A value of one attack of the weapon in the hands, or 0 without a weapon.
    fn of_attack<T: Default>(
        &self,
        attack: usize,
        value: impl Fn(&HeldWeapon, usize) -> T,
    ) -> Option<T> {
        let attack = (1..=2).contains(&attack).then(|| attack - 1)?;
        Some(self.appearance.held_weapon().map(|held| value(held, attack)).unwrap_or_default())
    }
}

fn rounded_up(value: f32) -> f32 {
    (f64::from(value) + 0.99).floor() as f32
}
