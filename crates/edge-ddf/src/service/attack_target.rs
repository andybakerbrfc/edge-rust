use edge_core::domain::{Attack, AttackFlags, AttackStyle, ClassSet, Definitions, ThingType};
use edge_parse::domain::{FlagName, SourceProblem, find_choice, leading_float, same_name};
use log::warn;

use crate::service::damage_fields::set_damage;
use crate::service::entry_target::{EntryTarget, field_of_group, match_field};
use crate::service::thing_target::{ThingNotes, check_model_skin, set_thing_field};
use crate::service::value_reader::{ValueReader, class_set};

/// `attack_specials`
const SPECIALS: &[FlagName<AttackFlags>] = &[
    FlagName("SMOKING_TRACER", AttackFlags::TRACE_SMOKE, true),
    FlagName("KILL_FAILED_SPAWN", AttackFlags::KILL_FAILED_SPAWN, true),
    FlagName("REMOVE_FAILED_SPAWN", AttackFlags::KILL_FAILED_SPAWN, false),
    FlagName("PRESTEP_SPAWN", AttackFlags::PRESTEP_SPAWN, true),
    FlagName("SPAWN_TELEFRAGS", AttackFlags::SPAWN_TELEFRAGS, true),
    FlagName("NEED_SIGHT", AttackFlags::NEED_SIGHT, true),
    FlagName("FACE_TARGET", AttackFlags::FACE_TARGET, true),
    FlagName("FORCE_AIM", AttackFlags::FORCE_AIM, true),
    FlagName("ANGLED_SPAWN", AttackFlags::ANGLED_SPAWN, true),
    FlagName("PLAYER_ATTACK", AttackFlags::PLAYER, true),
    FlagName("TRIGGER_LINES", AttackFlags::NO_TRIGGER_LINES, false),
    FlagName("SILENT_TO_MONSTERS", AttackFlags::SILENT_TO_MONSTERS, true),
    FlagName("TARGET", AttackFlags::NO_TARGET, false),
    FlagName("VAMPIRE", AttackFlags::VAMPIRE, true),
    // -AJA- backwards compatibility cruft...
    FlagName("NOAMMO", AttackFlags::NONE, true),
];

/// `attack_class`
///
/// -KM- 1998/11/25 Added new attack type for BFG: Spray
const STYLES: &[(&str, AttackStyle)] = &[
    ("NONE", AttackStyle::None),
    ("PROJECTILE", AttackStyle::Projectile),
    ("SPAWNER", AttackStyle::Spawner),
    ("TRIPLE_SPAWNER", AttackStyle::TripleSpawner),
    ("FIXED_SPREADER", AttackStyle::Spreader),
    ("RANDOM_SPREADER", AttackStyle::RandomSpread),
    ("SHOT", AttackStyle::Shot),
    ("TRACKER", AttackStyle::Tracker),
    ("CLOSECOMBAT", AttackStyle::CloseCombat),
    ("SHOOTTOSPOT", AttackStyle::ShootToSpot),
    ("SKULLFLY", AttackStyle::SkullFly),
    ("SMARTPROJECTILE", AttackStyle::SmartProjectile),
    ("SPRAY", AttackStyle::Spray),
];

/// What is remembered while the entry of an attack is read.
pub struct AttackNotes {
    thing: ThingNotes,
    // these logically belongs with buffer_atk:
    damage_range: f32,
    damage_multi: f32,
}

impl Default for AttackNotes {
    fn default() -> AttackNotes {
        AttackNotes { thing: ThingNotes::default(), damage_range: -1.0, damage_multi: -1.0 }
    }
}

// 1998/10/29 -KM- Finalisation of sound code.  SmartProjectile.
//
// -KM- 1998/09/27 Major changes to sound handling
//
// -KM- 1998/11/25 Accuracy + Translucency are now fraction.  Added a spare attack for BFG.
//
// -KM- 1999/01/29 Merged in thing commands, so there is one list of
//  thing commands for all types of things (scenery, items, creatures + projectiles)
impl EntryTarget for Attack {
    /// An unknown field is looked up in the list of things, and the message is
    /// about both.
    const FILE: &str = ThingType::FILE;
    const LABEL: &str = "attack";

    type Notes = AttackNotes;

    fn models(definitions: &mut Definitions) -> &mut Vec<Attack> {
        &mut definitions.attacks
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<Attack, SourceProblem> {
        let message = "New attack entry is missing a name!";
        Ok(Attack::new(reader.name_or(name, message, "ATTACK_WITH_NO_NAME")?))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    fn find(models: &[Attack], new: &Attack) -> Option<usize> {
        models.iter().position(|attack| same_name(&attack.name, &new.name))
    }

    fn reset(&mut self, new: Attack) {
        *self = Attack { name: std::mem::take(&mut self.name), ..new };
    }

    /// Attacks are never forgotten.
    fn clear_all(_attacks: &mut Vec<Attack>) {
        warn!("Ignoring #CLEARALL in attacks.ddf");
    }

    fn set(
        &mut self,
        notes: &mut AttackNotes,
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        // first, check attack commands
        let found = match field_of_group(field, "DAMAGE") {
            Some(field) => set_damage(&mut self.damage, field, value, reader)?,
            None => set_attack_field(self, notes, field, value, reader)?,
        };
        if found {
            return Ok(true);
        }
        // we need to create an MOBJ for this attack
        let name = &self.name;
        let new_thing = || Box::new(attack_thing(name));
        let thing = self.thing.get_or_insert_with(new_thing);
        set_thing_field(thing, &mut notes.thing, field, value, reader)
    }

    fn finish(
        &mut self,
        notes: &mut AttackNotes,
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        // handle attacks that have mobjs
        if let Some(thing) = &mut self.thing {
            notes.thing.states.finish(&mut thing.states, reader)?;

            // check MOBJ stuff
            let damage = thing.explode_damage.nominal;
            if damage < 0.0 {
                reader.tolerate(format!("Bad EXPLODE_DAMAGE.VAL value {damage:.6} in DDF."))?;
            }
            let radius = thing.explode_radius;
            if radius < 0.0 {
                reader.tolerate(format!("Bad EXPLODE_RADIUS value {radius:.6} in DDF."))?;
            }
            check_model_skin(thing.model_skin, reader)?;
            let radius = thing.lights[0].radius;
            if radius > 512.0 {
                reader.warn(format!("DLIGHT RADIUS value {radius:.1} too large (over 512)."));
            }
        }

        // check DAMAGE stuff
        let damage = self.damage.nominal;
        if damage < 0.0 {
            reader.tolerate(format!("Bad DAMAGE.VAL value {damage:.6} in DDF."))?;
        }

        // compute an attack class, if none specified
        if self.class == ClassSet::EMPTY {
            let class = match self.style {
                _ if self.thing.is_some() => b'M',
                AttackStyle::CloseCombat | AttackStyle::SkullFly => b'C',
                _ => b'B',
            };
            self.class.insert_range(class, class);
        }

        // -AJA- 2001/01/27: Backwards compatibility
        if notes.damage_range > 0.0 {
            self.damage.nominal = notes.damage_range;
            if notes.damage_multi > 0.0 {
                self.damage.linear_max = notes.damage_range * notes.damage_multi;
            }
        }

        // -AJA- 2005/08/06: Berserk backwards compatibility
        if same_name(&self.name, "PLAYER_PUNCH") && self.berserk_multiply == 1.0 {
            self.berserk_multiply = 10.0;
        }

        // TODO: check more stuff...
        Ok(())
    }

    fn store(notes: AttackNotes, definitions: &mut Definitions) {
        notes.thing.store(definitions);
    }
}

/// `CreateAtkMobj`
fn attack_thing(name: &str) -> ThingType {
    // determine a name
    let name: String = format!("atk:{name}").chars().take(253).collect();
    ThingType::new(name, ThingType::ATTACK_NUMBER)
}

/// `attack_commands`
fn set_attack_field(
    attack: &mut Attack,
    notes: &mut AttackNotes,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        "TEMPLATE" => {
            let attacks = &reader.definitions().attacks;
            let found = attacks.iter().position(|other| same_name(&other.name, value));
            let message = format!("Unknown attack template: '{value}'");
            let other = reader.template(attacks, found, message)?;
            *attack = Attack { name: std::mem::take(&mut attack.name), ..other.clone() };
            if let Some(thing) = &mut attack.thing {
                thing.name = attack_thing(&attack.name).name;
            }
            notes.thing.states.begin_range();
        },
        // backward compatibility...
        //
        // The C++ version uses `atof`, which accepts everything.
        "DAMAGE_RANGE" => notes.damage_range = leading_float(value).unwrap_or(0.0),
        "DAMAGE_MULTI" => notes.damage_multi = leading_float(value).unwrap_or(0.0),

        // `DDF_AtkGetType`
        "ATTACKTYPE" => match find_choice(value, STYLES) {
            Some(style) => attack.style = style,
            None => {
                let message = format!("DDF_AtkGetType: No such attack type '{value}'");
                reader.tolerate(message)?;
                attack.style = AttackStyle::Shot;
            }
        },
        // `DDF_AtkGetSpecial`
        "ATTACK_SPECIAL" => {
            let message = "DDF_AtkGetSpecials: Unknown Attack Special";
            reader.flag(value, SPECIALS, message, |flag, on| attack.flags.set(flag, on))?;
        },
        "ACCURACY_SLOPE" => attack.accuracy_slope = reader.slope(value)?,
        "ACCURACY_ANGLE" => attack.accuracy_angle = reader.angle(value)?,
        "ATTACK_HEIGHT" => attack.height = reader.float(value)?,
        "SHOTCOUNT" => reader.read_integer(value, &mut attack.count)?,
        "X_OFFSET" => attack.x_offset = reader.float(value)?,
        "Y_OFFSET" => attack.y_offset = reader.float(value)?,
        "ANGLE_OFFSET" => attack.angle_offset = reader.angle(value)?,
        "SLOPE_OFFSET" => attack.slope_offset = reader.slope(value)?,
        "ATTACKRANGE" => attack.range = reader.float(value)?,
        "TOO_CLOSE_RANGE" => reader.read_integer(value, &mut attack.too_close)?,
        "BERSERK_MULTIPLY" => attack.berserk_multiply = reader.float(value)?,
        "NO_TRACE_CHANCE" => attack.no_trace_chance = reader.percent(value)?,
        "KEEP_FIRING_CHANCE" => attack.keep_firing_chance = reader.percent(value)?,
        "TRACE_ANGLE" => attack.trace_angle = reader.angle(value)?,
        "ASSAULT_SPEED" => attack.assault_speed = reader.float(value)?,
        "ATTEMPT_SOUND" => attack.attempt_sound = reader.sound_name(value)?,
        "ENGAGED_SOUND" => attack.engaged_sound = reader.sound_name(value)?,
        "SPAWNED_OBJECT" => attack.spawned_object = value.to_owned(),
        "SPAWN_OBJECT_STATE" => attack.spawned_state = value.to_owned(),
        "SPAWN_LIMIT" => reader.read_integer(value, &mut attack.spawn_limit)?,
        "PUFF" => attack.puff = value.to_owned(),
        "ATTACK_CLASS" => attack.class = class_set(value),
        // -AJA- backward compatibility cruft...
        "DAMAGE" => attack.damage.nominal = reader.float(value)?,
    })
}
