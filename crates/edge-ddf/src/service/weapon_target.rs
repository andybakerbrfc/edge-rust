use edge_core::domain::{Definitions, Weapon, WeaponAttack, WeaponFlags};
use edge_parse::domain::{FlagName, SourceProblem, find_ammo, same_name};

use crate::service::action_names::WEAPON_ACTIONS;
use crate::service::entry_target::{EntryTarget, match_field};
use crate::service::state_reader::{StateNotes, StateStarter};
use crate::service::thing_target::check_model_skin;
use crate::service::value_reader::ValueReader;

/// `weapon_starters`
const STARTERS: &[StateStarter<Weapon>] = &[
    StateStarter("UP", "UP", |w| &mut w.up_state),
    StateStarter("DOWN", "DOWN", |w| &mut w.down_state),
    StateStarter("READY", "READY", |w| &mut w.ready_state),
    StateStarter("EMPTY", "EMPTY", |w| &mut w.empty_state),
    StateStarter("IDLE", "READY", |w| &mut w.idle_state),
    StateStarter("CROSSHAIR", "CROSSHAIR", |w| &mut w.crosshair_state),
    StateStarter("ZOOM", "ZOOM", |w| &mut w.zoom_state),
    StateStarter("ATTACK", "READY", |w| &mut w.attacks[0].attack_state),
    StateStarter("RELOAD", "READY", |w| &mut w.attacks[0].reload_state),
    StateStarter("DISCARD", "READY", |w| &mut w.attacks[0].discard_state),
    StateStarter("WARMUP", "ATTACK", |w| &mut w.attacks[0].warmup_state),
    StateStarter("FLASH", "REMOVE", |w| &mut w.attacks[0].flash_state),
    StateStarter("SECATTACK", "READY", |w| &mut w.attacks[1].attack_state),
    StateStarter("SECRELOAD", "READY", |w| &mut w.attacks[1].reload_state),
    StateStarter("SECDISCARD", "READY", |w| &mut w.attacks[1].discard_state),
    StateStarter("SECWARMUP", "SECATTACK", |w| &mut w.attacks[1].warmup_state),
    StateStarter("SECFLASH", "REMOVE", |w| &mut w.attacks[1].flash_state),
];

/// `weapon_specials`
const SPECIALS: &[FlagName<WeaponFlags>] = &[
    FlagName("SILENT_TO_MONSTERS", WeaponFlags::SILENT_TO_MONSTERS, true),
    FlagName("ANIMATED", WeaponFlags::ANIMATED, true),
    FlagName("SWITCH", WeaponFlags::SWITCH_AWAY, true),
    FlagName("TRIGGER", WeaponFlags::TRIGGER, true),
    FlagName("FRESH", WeaponFlags::FRESH, true),
    FlagName("MANUAL", WeaponFlags::MANUAL, true),
    FlagName("PARTIAL", WeaponFlags::PARTIAL, true),
];

// -KM- 1998/11/25 File Written
impl EntryTarget for Weapon {
    const FILE: &str = "weapons.ddf";
    const LABEL: &str = "weapon";

    type Notes = StateNotes;

    fn models(definitions: &mut Definitions) -> &mut Vec<Weapon> {
        &mut definitions.weapons
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<Weapon, SourceProblem> {
        let message = "New weapon entry is missing a name!";
        Ok(Weapon::new(reader.name_or(name, message, "WEAPON_WITH_NO_NAME")?))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    fn find(models: &[Weapon], new: &Weapon) -> Option<usize> {
        models.iter().position(|weapon| same_name(&weapon.name, &new.name))
    }

    fn reset(&mut self, new: Weapon) {
        *self = Weapon { name: std::mem::take(&mut self.name), ..new };
    }

    fn clear_all(models: &mut Vec<Weapon>) {
        // not safe to delete weapons, there are (integer) references

        // not using SetDisabledCount() since it breaks castle.wad
        for weapon in models {
            weapon.no_cheat = true;
            weapon.auto_give = false;
        }
    }

    fn set(
        &mut self,
        notes: &mut StateNotes,
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        if same_name(field, "TEMPLATE") {
            let weapons = &reader.definitions().weapons;
            let found = weapons.iter().position(|weapon| same_name(&weapon.name, value));
            let message = format!("Unknown weapon template: '{value}'");
            let other = reader.template(weapons, found, message)?;
            *self = Weapon { name: std::mem::take(&mut self.name), ..other.clone() };
            notes.begin_range();
            return Ok(true);
        }
        Ok(set_weapon_field(self, field, value, reader)?
            || set_attack_field(&mut self.attacks[0], field, value, reader)?
            || match second_attack_field(field) {
                Some(field) => set_attack_field(&mut self.attacks[1], field, value, reader)?,
                None => false,
            }
            || notes.set(self, field, value, reader, STARTERS, WEAPON_ACTIONS)?)
    }

    fn finish(
        &mut self,
        notes: &mut StateNotes,
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        if !notes.has_states() {
            return Err(reader.problem(format!("Weapon `{}' has missing states.", self.name)));
        }
        notes.finish(&mut self.states, reader)?;

        // check stuff...
        check_attack(&mut self.attacks[0], "", reader)?;
        check_attack(&mut self.attacks[1], "SEC_", reader)?;

        if self.shared_clip {
            let [first, second] = &self.attacks;
            if first.clip_size == 0 {
                let message = "SHARED_CLIP requires a clip weapon (missing CLIPSIZE)";
                return Err(reader.problem(message));
            }
            if second.attack_state.is_none() {
                let message = "SHARED_CLIP used without secondary attack states.";
                return Err(reader.problem(message));
            }
            if second.ammo.is_some() || second.ammo_per_shot != 0 || second.clip_size != 0 {
                let message =
                    "SHARED_CLIP cannot be used with SEC_AMMO or SEC_CLIPSIZE commands.";
                return Err(reader.problem(message));
            }
        }
        check_model_skin(self.model_skin, reader)?;

        // backwards compatibility
        if self.priority < 0 {
            reader.tolerate("Using PRIORITY=-1 in weapons.ddf is obsolete !")?;
            self.dangerous = true;
            self.priority = 10;
        }
        Ok(())
    }

    fn store(notes: StateNotes, definitions: &mut Definitions) {
        notes.store(&mut definitions.states);
    }
}

/// `prefix` is that of the fields, for messages.
fn check_attack(
    attack: &mut WeaponAttack,
    prefix: &str,
    reader: &ValueReader,
) -> Result<(), SourceProblem> {
    if attack.ammo_per_shot < 0 {
        let count = attack.ammo_per_shot;
        reader.tolerate(format!("Bad {prefix}AMMOPERSHOT value for weapon: {count}"))?;
        attack.ammo_per_shot = 0;
    }
    // zero values for ammopershot really mean infinite ammo
    if attack.ammo_per_shot == 0 {
        attack.ammo = None;
    }
    if attack.clip_size < 0 {
        let size = attack.clip_size;
        reader.tolerate(format!("Bad {prefix}CLIPSIZE value for weapon: {size}"))?;
        attack.clip_size = 0;
    }
    // check if clip_size + ammopershot makes sense
    //
    // With ammunition, the divisor is not zero.
    let (count, size) = (attack.ammo_per_shot, attack.clip_size);
    if size > 0 && attack.ammo.is_some() && (size < count || size % count != 0) {
        reader.tolerate(format!(
            "{prefix}AMMOPERSHOT={count} incompatible with {prefix}CLIPSIZE={size}"
        ))?;
        attack.ammo_per_shot = 1;
    }
    // DISCARD states require the PARTIAL special
    if attack.discard_state.is_some() && !attack.special.contains(WeaponFlags::PARTIAL) {
        let message = format!("Cannot use {prefix}DISCARD states with NO_PARTIAL special.");
        return Err(reader.problem(message));
    }
    Ok(())
}

/// The name of the same field for the first attack.
fn second_attack_field(field: &str) -> Option<&str> {
    // -AJA- backwards compatibility cruft...
    if same_name(field, "SECOND_ATTACK") {
        return Some("ATTACK");
    }
    let names = ["AMMOTYPE", "AMMOPERSHOT", "CLIPSIZE", "AUTOMATIC", "ATTACK", "SPECIAL"];
    names.into_iter().find(|name| same_name(field, &format!("SEC_{name}")))
}

/// The fields which a weapon has for both attacks.
fn set_attack_field(
    attack: &mut WeaponAttack,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        // `DDF_WGetAmmo`
        "AMMOTYPE" => match find_ammo(value) {
            Some(ammo) => attack.ammo = ammo,
            None => reader.tolerate(format!("Unknown Ammo type '{value}'"))?,
        },
        "AMMOPERSHOT" => reader.read_integer(value, &mut attack.ammo_per_shot)?,
        "CLIPSIZE" => reader.read_integer(value, &mut attack.clip_size)?,
        "AUTOMATIC" => attack.automatic = reader.boolean(value)?,
        "ATTACK" => attack.attack = reader.attack_name(value)?,
        // `DDF_WGetSpecialFlags`
        "SPECIAL" => {
            let message = "DDF_WGetSpecialFlags: Unknown Special";
            reader.flag(value, SPECIALS, message, |flag, on| attack.special.set(flag, on))?;
        },
    })
}

/// The other fields (`weapon_commands`).
fn set_weapon_field(
    weapon: &mut Weapon,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        "EJECT_ATTACK" => weapon.eject_attack = reader.attack_name(value)?,
        "FREE" => weapon.auto_give = reader.boolean(value)?,
        "BINDKEY" => reader.read_integer(value, &mut weapon.bind_key)?,
        "PRIORITY" => reader.read_integer(value, &mut weapon.priority)?,
        "DANGEROUS" => weapon.dangerous = reader.boolean(value)?,
        // `DDF_WGetUpgrade`
        "UPGRADES" => {
            let weapons = &reader.definitions().weapons;
            let found = weapons.iter().find(|other| same_name(&other.name, value));
            weapon.upgraded_weapon = found.map(|other| other.name.clone());
            if found.is_none() {
                reader.warn(format!("Unknown weapon: {value}"));
            }
        },
        "IDLE_SOUND" => weapon.idle_sound = reader.sound_name(value)?,
        "ENGAGED_SOUND" => weapon.engaged_sound = reader.sound_name(value)?,
        "HIT_SOUND" => weapon.hit_sound = reader.sound_name(value)?,
        "START_SOUND" => weapon.start_sound = reader.sound_name(value)?,
        "NOTHRUST" => weapon.no_thrust = reader.boolean(value)?,
        "FEEDBACK" => weapon.feedback = reader.boolean(value)?,
        "KICK" => weapon.kick = reader.float(value)?,
        "ZOOM_FOV" => weapon.zoom_fov = reader.angle(value)?,
        "REFIRE_INACCURATE" => weapon.refire_inaccurate = reader.boolean(value)?,
        "SHOW_CLIP" => weapon.show_clip = reader.boolean(value)?,
        "SHARED_CLIP" => weapon.shared_clip = reader.boolean(value)?,
        "BOBBING" => weapon.bobbing = reader.percent(value)?,
        "SWAYING" => weapon.swaying = reader.percent(value)?,
        "IDLE_WAIT" => reader.read_time(value, &mut weapon.idle_wait)?,
        "IDLE_CHANCE" => weapon.idle_chance = reader.percent(value)?,
        "MODEL_SKIN" => reader.read_integer(value, &mut weapon.model_skin)?,
        "MODEL_ASPECT" => weapon.model_aspect = reader.float(value)?,
        "MODEL_BIAS" => weapon.model_bias = reader.float(value)?,
        "MODEL_FORWARD" => weapon.model_forward = reader.float(value)?,
        "MODEL_SIDE" => weapon.model_side = reader.float(value)?,
        // -AJA- backwards compatibility cruft...
        "SOUND1" => weapon.sound1 = reader.sound_name(value)?,
        "SOUND2" => weapon.sound2 = reader.sound_name(value)?,
        "SOUND3" => weapon.sound3 = reader.sound_name(value)?,
    })
}
