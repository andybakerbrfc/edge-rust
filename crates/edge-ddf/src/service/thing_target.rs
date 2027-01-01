// Moving Object Setup and Parser Code
//
// -ACB- 1998/08/04 Written.
// -ACB- 1998/09/12 Use DDF_MainGetFixed for fixed number references.
// -ACB- 1998/09/13 Use DDF_MainGetTime for Time count references.
// -KM- 1998/11/25 Translucency is now a fixed_t. Fixed spelling of available.
// -KM- 1998/12/16 No limit on number of ammo types.

use edge_core::domain::{
    Angle, Benefit, BenefitKind, Definitions, DynamicLight, DynamicLightKind, ExtendedFlags,
    GlowKind, HyperFlags, PickupEffect, Powerup, SharedList, SpriteAlignment, ThingFlags, ThingType,
    Weakness,
};
use edge_parse::domain::{
    BenefitText, FlagChange, FlagName, Scanner, SourceProblem, find_choice, find_flag, find_powerup,
    leading_integer, read_benefit, same_name, to_integer,
};
use log::warn;

use crate::service::action_names::THING_ACTIONS;
use crate::service::damage_fields::set_damage;
use crate::service::entry_target::{EntryTarget, field_of_group, match_field};
use crate::service::state_reader::{StateNotes, StateStarter};
use crate::service::value_reader::{ValueReader, class_set};

/// `NUM_FX_SLOT`
const EFFECT_SLOTS: i32 = 30;

/// `thing_starters`
const STARTERS: &[StateStarter<ThingType>] = &[
    StateStarter("SPAWN", "IDLE", |t| &mut t.spawn_state),
    StateStarter("IDLE", "IDLE", |t| &mut t.idle_state),
    StateStarter("CHASE", "CHASE", |t| &mut t.chase_state),
    StateStarter("PAIN", "IDLE", |t| &mut t.pain_state),
    StateStarter("MISSILE", "IDLE", |t| &mut t.missile_state),
    StateStarter("MELEE", "IDLE", |t| &mut t.melee_state),
    StateStarter("DEATH", "REMOVE", |t| &mut t.death_state),
    StateStarter("OVERKILL", "REMOVE", |t| &mut t.overkill_state),
    StateStarter("RESPAWN", "IDLE", |t| &mut t.raise_state),
    StateStarter("RESURRECT", "IDLE", |t| &mut t.resurrect_state),
    StateStarter("MEANDER", "MEANDER", |t| &mut t.meander_state),
    StateStarter("BOUNCE", "IDLE", |t| &mut t.bounce_state),
    StateStarter("TOUCH", "IDLE", |t| &mut t.touch_state),
    StateStarter("RELOAD", "IDLE", |t| &mut t.reload_state),
    StateStarter("GIB", "REMOVE", |t| &mut t.gib_state),
];

// -KM- 1998/11/25 Translucency to fractional.
// -KM- 1998/12/16 Added individual flags for all.
// -AJA- 2000/02/02: Split into two lists.

/// `normal_specials`
const SPECIALS: &[FlagName<ThingFlags>] = &[
    FlagName("AMBUSH", ThingFlags::AMBUSH, true),
    FlagName("FUZZY", ThingFlags::FUZZY, true),
    FlagName("SOLID", ThingFlags::SOLID, true),
    FlagName("ON_CEILING", ThingFlags::SPAWN_CEILING.and(ThingFlags::NO_GRAVITY), true),
    FlagName("FLOATER", ThingFlags::FLOAT.and(ThingFlags::NO_GRAVITY), true),
    FlagName("INERT", ThingFlags::NO_BLOCKMAP, true),
    FlagName("TELEPORT_TYPE", ThingFlags::NO_GRAVITY, true),
    FlagName("LINKS", ThingFlags::NO_BLOCKMAP.and(ThingFlags::NO_SECTOR), false),
    FlagName("DAMAGESMOKE", ThingFlags::NO_BLOOD, true),
    FlagName("SHOOTABLE", ThingFlags::SHOOTABLE, true),
    FlagName("COUNT_AS_KILL", ThingFlags::COUNT_KILL, true),
    FlagName("COUNT_AS_ITEM", ThingFlags::COUNT_ITEM, true),
    FlagName("SKULLFLY", ThingFlags::SKULL_FLY, true),
    FlagName("SPECIAL", ThingFlags::SPECIAL, true),
    FlagName("SECTOR", ThingFlags::NO_SECTOR, false),
    FlagName("BLOCKMAP", ThingFlags::NO_BLOCKMAP, false),
    FlagName("SPAWNCEILING", ThingFlags::SPAWN_CEILING, true),
    FlagName("GRAVITY", ThingFlags::NO_GRAVITY, false),
    FlagName("DROPOFF", ThingFlags::DROP_OFF, true),
    FlagName("PICKUP", ThingFlags::PICKUP, true),
    FlagName("CLIP", ThingFlags::NO_CLIP, false),
    FlagName("SLIDER", ThingFlags::SLIDE, true),
    FlagName("FLOAT", ThingFlags::FLOAT, true),
    FlagName("TELEPORT", ThingFlags::TELEPORT, true),
    FlagName("MISSILE", ThingFlags::MISSILE, true), // has a special check
    FlagName("BARE_MISSILE", ThingFlags::MISSILE, true),
    FlagName("DROPPED", ThingFlags::DROPPED, true),
    FlagName("CORPSE", ThingFlags::CORPSE, true),
    FlagName("STEALTH", ThingFlags::STEALTH, true),
    FlagName("DEATHMATCH", ThingFlags::NOT_DEATHMATCH, false),
    FlagName("TOUCHY", ThingFlags::TOUCHY, true),
];

/// `extended_specials`
const EXTENDED_SPECIALS: &[FlagName<ExtendedFlags>] = &[
    FlagName("RESPAWN", ExtendedFlags::NO_RESPAWN, false),
    FlagName("RESURRECT", ExtendedFlags::NO_RESURRECT, false),
    FlagName("DISLOYAL", ExtendedFlags::DISLOYAL_TYPE, true),
    FlagName("TRIGGER_HAPPY", ExtendedFlags::TRIGGER_HAPPY, true),
    FlagName("ATTACK_HURTS", ExtendedFlags::OWN_ATTACK_HURTS, true),
    FlagName("EXPLODE_IMMUNE", ExtendedFlags::EXPLODE_IMMUNE, true),
    FlagName("ALWAYS_LOUD", ExtendedFlags::ALWAYS_LOUD, true),
    FlagName("BOSSMAN", ExtendedFlags::EXPLODE_IMMUNE.and(ExtendedFlags::ALWAYS_LOUD), true),
    FlagName("NEVERTARGETED", ExtendedFlags::NEVER_TARGET, true),
    FlagName("GRAV_KILL", ExtendedFlags::NO_GRAVITY_KILL, false),
    FlagName("GRUDGE", ExtendedFlags::NO_GRUDGE, false),
    FlagName("BOUNCE", ExtendedFlags::BOUNCE, true),
    FlagName("EDGEWALKER", ExtendedFlags::EDGE_WALKER, true),
    FlagName("GRAVFALL", ExtendedFlags::GRAVITY_FALL, true),
    FlagName("CLIMBABLE", ExtendedFlags::CLIMBABLE, true),
    FlagName("WATERWALKER", ExtendedFlags::WATER_WALKER, true),
    FlagName("MONSTER", ExtendedFlags::MONSTER, true),
    FlagName("CROSSLINES", ExtendedFlags::CROSS_LINES, true),
    FlagName("FRICTION", ExtendedFlags::NO_FRICTION, false),
    FlagName("USABLE", ExtendedFlags::USABLE, true),
    FlagName("BLOCK_SHOTS", ExtendedFlags::BLOCK_SHOTS, true),
    FlagName("TUNNEL", ExtendedFlags::TUNNEL, true),
    FlagName("SIMPLE_ARMOUR", ExtendedFlags::SIMPLE_ARMOUR, true),
];

/// `hyper_specials`
const HYPER_SPECIALS: &[FlagName<HyperFlags>] = &[
    FlagName("FORCE_PICKUP", HyperFlags::FORCE_PICKUP, true),
    FlagName("SIDE_IMMUNE", HyperFlags::SIDE_IMMUNE, true),
    FlagName("SIDE_GHOST", HyperFlags::SIDE_GHOST, true),
    FlagName("ULTRA_LOYAL", HyperFlags::ULTRA_LOYAL, true),
    FlagName("ZBUFFER", HyperFlags::NO_Z_BUFFER, false),
    FlagName("HOVER", HyperFlags::HOVER, true),
    FlagName("PUSHABLE", HyperFlags::PUSHABLE, true),
    FlagName("POINT_FORCE", HyperFlags::POINT_FORCE, true),
    FlagName("PASS_MISSILE", HyperFlags::PASS_MISSILE, true),
    FlagName("INVULNERABLE", HyperFlags::INVULNERABLE, true),
    FlagName("VAMPIRE", HyperFlags::VAMPIRE, true),
    FlagName("AUTOAIM", HyperFlags::NO_AUTO_AIM, false),
    FlagName("TILT", HyperFlags::TILT, true),
];

/// `dlight_type_names`
const LIGHTS: &[(&str, DynamicLightKind)] = &[
    ("NONE", DynamicLightKind::None),
    ("MODULATE", DynamicLightKind::Modulate),
    ("ADD", DynamicLightKind::Add),
    // backwards compatibility
    ("LINEAR", DynamicLightKind::CompatLinear),
    ("QUADRATIC", DynamicLightKind::CompatQuadratic),
    ("CONSTANT", DynamicLightKind::CompatLinear),
];

/// `glow_type_names`
const GLOWS: &[(&str, GlowKind)] =
    &[("FLOOR", GlowKind::Floor), ("CEILING", GlowKind::Ceiling), ("WALL", GlowKind::Wall)];

/// `sprite_yalign_names`
const ALIGNMENTS: &[(&str, SpriteAlignment)] = &[
    ("BOTTOM", SpriteAlignment::BottomUp),
    ("MIDDLE", SpriteAlignment::Middle),
    ("TOP", SpriteAlignment::TopDown),
];

/// What is remembered while an entry with the fields of a thing is read.
#[derive(Default)]
pub struct ThingNotes {
    pub states: StateNotes,
    /// The number of new lists.
    new_lists: usize,
    /// Changed lists which other things can share.
    changed_benefits: Vec<SharedList<Benefit>>,
    changed_effects: Vec<SharedList<PickupEffect>>,
}

impl ThingNotes {
    /// A list is about to get its first item.
    fn name_list<T>(&mut self, list: &mut SharedList<T>, reader: &ValueReader) {
        if list.id.is_none() {
            list.id = Some(reader.definitions().shared_lists + self.new_lists);
            self.new_lists += 1;
        }
    }

    /// Adds the states, and changes the lists of all things which share them.
    pub fn store(self, definitions: &mut Definitions) {
        self.states.store(&mut definitions.states);
        definitions.shared_lists += self.new_lists;
        if self.changed_benefits.is_empty() && self.changed_effects.is_empty() {
            return;
        }
        let attacks = definitions.attacks.iter_mut();
        let things = attacks.filter_map(|attack| attack.thing.as_deref_mut());
        for thing in things.chain(&mut definitions.things) {
            for changed in &self.changed_benefits {
                copy_if_shared(&mut thing.initial_benefits, changed);
                copy_if_shared(&mut thing.lose_benefits, changed);
                copy_if_shared(&mut thing.pickup_benefits, changed);
            }
            for changed in &self.changed_effects {
                copy_if_shared(&mut thing.pickup_effects, changed);
            }
        }
    }
}

fn copy_if_shared<T: Clone>(list: &mut SharedList<T>, changed: &SharedList<T>) {
    if list.id == changed.id {
        *list = changed.clone();
    }
}

impl EntryTarget for ThingType {
    const FILE: &str = "thing/attack";
    const LABEL: &str = "thing";
    const MOVES_TO_END: bool = true;

    type Notes = ThingNotes;

    fn models(definitions: &mut Definitions) -> &mut Vec<ThingType> {
        &mut definitions.things
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<ThingType, SourceProblem> {
        let (name, number) = name.split_once(':').unwrap_or((name, ""));
        let number = leading_integer(number, 10).max(0);
        let message = "New thing entry is missing a name!";
        let name = reader.name_or(name, message, "THING_WITH_NO_NAME")?;
        Ok(ThingType::new(name, number))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    fn find(models: &[ThingType], new: &ThingType) -> Option<usize> {
        models.iter().position(|thing| same_name(&thing.name, &new.name))
    }

    fn reset(&mut self, new: ThingType) {
        *self = ThingType { name: std::mem::take(&mut self.name), ..new };
    }

    fn extend(&mut self, new: &ThingType) {
        if new.number > 0 {
            self.number = new.number;
        }
    }

    /// Things are never forgotten.
    fn clear_all(_things: &mut Vec<ThingType>) {
        warn!("Ignoring #CLEARALL in things.ddf");
    }

    fn set(
        &mut self,
        notes: &mut ThingNotes,
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        if same_name(field, "TEMPLATE") {
            let things = &reader.definitions().things;
            let found = things.iter().position(|thing| same_name(&thing.name, value));
            let problem = if found.is_some() { "Bad" } else { "Unknown" };
            let message = format!("{problem} thing template: '{value}'");
            let other = reader.template(things, found, message)?;
            self.copy_from(other);
            notes.states.begin_range();
            return Ok(true);
        }
        set_thing_field(self, notes, field, value, reader)
    }

    fn finish(
        &mut self,
        notes: &mut ThingNotes,
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        notes.states.finish(&mut self.states, reader)?;

        // count-as-kill things are automatically monsters
        if self.flags.contains(ThingFlags::COUNT_KILL) {
            self.extended_flags.set(ExtendedFlags::MONSTER, true);
        }
        // countable items are always pick-up-able
        if self.flags.contains(ThingFlags::COUNT_ITEM) {
            self.hyper_flags.set(HyperFlags::FORCE_PICKUP, true);
        }
        // shootable things are always pushable
        if self.flags.contains(ThingFlags::SHOOTABLE) {
            self.hyper_flags.set(HyperFlags::PUSHABLE, true);
        }

        // check stuff...
        if self.mass < 1.0 {
            reader.tolerate(format!("Bad MASS value {:.6} in DDF.", self.mass))?;
            self.mass = 1.0;
        }

        // check CAST stuff
        if self.cast_order > 0 {
            if self.chase_state.is_none() {
                return Err(reader.problem("Cast object must have CHASE states !"));
            }
            if self.death_state.is_none() {
                return Err(reader.problem("Cast object must have DEATH states !"));
            }
        }

        // check DAMAGE stuff
        let damage = self.explode_damage.nominal;
        if damage < 0.0 {
            reader.tolerate(format!("Bad EXPLODE_DAMAGE.VAL value {damage:.6} in DDF."))?;
        }
        if self.explode_radius < 0.0 {
            let message = format!("Bad EXPLODE_RADIUS value {:.6} in DDF.", self.explode_radius);
            return Err(reader.problem(message));
        }
        if self.reload_shots <= 0 {
            let message = format!("Bad RELOAD_SHOTS value {} in DDF.", self.reload_shots);
            return Err(reader.problem(message));
        }
        let damage = self.choke_damage.nominal;
        if damage < 0.0 {
            reader.tolerate(format!("Bad CHOKE_DAMAGE.VAL value {damage:.6} in DDF."))?;
        }
        check_model_skin(self.model_skin, reader)?;
        // The C++ version stopped with "More too large DLIGHT_RADIUS values
        // found...." after three of them.
        let radius = self.lights[0].radius;
        if radius > 512.0 {
            reader.warn(format!("DLIGHT_RADIUS value {radius:.1} too large (over 512)."));
        }
        // FIXME: check more stuff

        // backwards compatibility:
        self.idle_state = self.idle_state.or(self.spawn_state);
        self.convert_old_lights();
        Ok(())
    }

    fn store(notes: ThingNotes, definitions: &mut Definitions) {
        notes.store(definitions);
    }
}

pub fn check_model_skin(skin: i32, reader: &ValueReader) -> Result<(), SourceProblem> {
    if (0..=9).contains(&skin) {
        return Ok(());
    }
    Err(reader.problem(format!("Bad MODEL_SKIN value {skin} in DDF (must be 0-9).")))
}

/// The fields of things which attacks have too (`ThingParseField` and
/// `thing_commands`).
pub fn set_thing_field(
    thing: &mut ThingType,
    notes: &mut ThingNotes,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    // sub-commands
    let found = if let Some(field) = field_of_group(field, "DLIGHT") {
        set_light(&mut thing.lights[0], field, value, reader)?
    } else if let Some(field) = field_of_group(field, "DLIGHT2") {
        set_light(&mut thing.lights[1], field, value, reader)?
    } else if let Some(field) = field_of_group(field, "WEAKNESS") {
        set_weakness(&mut thing.weakness, field, value, reader)?
    } else if let Some(field) = field_of_group(field, "EXPLODE_DAMAGE") {
        set_damage(&mut thing.explode_damage, field, value, reader)?
    } else if let Some(field) = field_of_group(field, "CHOKE_DAMAGE") {
        set_damage(&mut thing.choke_damage, field, value, reader)?
    } else {
        set_plain_field(thing, notes, field, value, reader)?
    };
    if found {
        return Ok(true);
    }
    notes.states.set(thing, field, value, reader, STARTERS, THING_ACTIONS)
}

fn set_plain_field(
    thing: &mut ThingType,
    notes: &mut ThingNotes,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        // -AJA- this needs special handling (it touches several fields)
        "SPECIAL" | "PROJECTILE_SPECIAL" => set_special(thing, value, reader)?,

        "SPAWNHEALTH" => thing.spawn_health = reader.float(value)?,
        "RADIUS" => thing.radius = reader.float(value)?,
        "HEIGHT" => thing.height = reader.float(value)?,
        "MASS" => thing.mass = reader.float(value)?,
        "SPEED" => thing.speed = reader.float(value)?,
        "FAST" => thing.fast = reader.float(value)?,
        // If keyword is "NULL", then the mobj is not marked as extra.
        // Otherwise it is.
        "EXTRA" => thing.extended_flags.set(ExtendedFlags::EXTRA, !same_name(value, "NULL")),
        "RESPAWN_TIME" => reader.read_time(value, &mut thing.respawn_time)?,
        "FUSE" | "LIFESPAN" => reader.read_time(value, &mut thing.fuse)?,
        "PALETTE_REMAP" => thing.palette_remap = Some(reader.colourmap_name(value)?),
        "TRANSLUCENCY" => thing.translucency = reader.percent(value)?,
        "INITIAL_BENEFIT" => {
            let effects = &mut thing.pickup_effects;
            add_benefit(&mut thing.initial_benefits, effects, notes, value, reader)?;
        },
        "LOSE_BENEFIT" => {
            let effects = &mut thing.pickup_effects;
            add_benefit(&mut thing.lose_benefits, effects, notes, value, reader)?;
        },
        "PICKUP_BENEFIT" => {
            let effects = &mut thing.pickup_effects;
            add_benefit(&mut thing.pickup_benefits, effects, notes, value, reader)?;
        },
        "PICKUP_MESSAGE" => thing.pickup_message = Some(value.to_owned()),
        "PICKUP_EFFECT" => {
            if let Some(effect) = read_effect(value, reader)? {
                add_effect(&mut thing.pickup_effects, notes, effect, reader);
            }
        },
        "PAINCHANCE" => thing.pain_chance = reader.percent(value)?,
        "MINATTACK_CHANCE" => thing.min_attack_chance = reader.percent(value)?,
        "REACTION_TIME" => reader.read_time(value, &mut thing.reaction_time)?,
        "JUMP_DELAY" => reader.read_time(value, &mut thing.jump_delay)?,
        "JUMP_HEIGHT" => thing.jump_height = reader.float(value)?,
        "CROUCH_HEIGHT" => thing.crouch_height = reader.float(value)?,
        "VIEW_HEIGHT" => thing.view_height = reader.percent(value)?,
        "SHOT_HEIGHT" => thing.shot_height = reader.percent(value)?,
        "MAX_FALL" => thing.max_fall = reader.float(value)?,
        "CASTORDER" => reader.read_integer(value, &mut thing.cast_order)?,
        "CAST_TITLE" => thing.cast_title = value.to_owned(),
        // Reads player number and makes sure that maxplayer is large enough.
        "PLAYER" => {
            reader.read_integer(value, &mut thing.player_number)?;
            if thing.player_number > 32 {
                let number = thing.player_number;
                reader.warn(format!("Player number '{number}' will not work."));
            }
        },
        "SIDE" => thing.side = class_set(value),
        "CLOSE_ATTACK" => thing.close_attack = reader.attack_name(value)?,
        "RANGE_ATTACK" => thing.range_attack = reader.attack_name(value)?,
        "SPARE_ATTACK" => thing.spare_attack = reader.attack_name(value)?,
        "DROPITEM" => thing.drop_item = value.to_owned(),
        "BLOOD" => thing.blood = value.to_owned(),
        "RESPAWN_EFFECT" => thing.respawn_effect = value.to_owned(),
        "SPIT_SPOT" => thing.spit_spot = value.to_owned(),
        "PICKUP_SOUND" | "ACTIVE_SOUND" => thing.active_sound = reader.sound_name(value)?,
        "LAUNCH_SOUND" | "AMBIENT_SOUND" | "SIGHTING_SOUND" => {
            thing.see_sound = reader.sound_name(value)?;
        },
        "DEATH_SOUND" => thing.death_sound = reader.sound_name(value)?,
        "OVERKILL_SOUND" => thing.overkill_sound = reader.sound_name(value)?,
        "PAIN_SOUND" => thing.pain_sound = reader.sound_name(value)?,
        "STARTCOMBAT_SOUND" => thing.attack_sound = reader.sound_name(value)?,
        "WALK_SOUND" => thing.walk_sound = reader.sound_name(value)?,
        "JUMP_SOUND" => thing.jump_sound = reader.sound_name(value)?,
        "NOWAY_SOUND" => thing.no_way_sound = reader.sound_name(value)?,
        "OOF_SOUND" => thing.oof_sound = reader.sound_name(value)?,
        "GASP_SOUND" => thing.gasp_sound = reader.sound_name(value)?,
        "FLOAT_SPEED" => thing.float_speed = reader.float(value)?,
        "STEP_SIZE" => thing.step_size = reader.float(value)?,
        "SPRITE_SCALE" => thing.scale = reader.float(value)?,
        "SPRITE_ASPECT" => thing.aspect = reader.float(value)?,
        // -AJA- 2007/08/08
        "SPRITE_YALIGN" => {
            let message = "DDF_MobjGetYAlign: Unknown alignment";
            reader.choice(value, ALIGNMENTS, message, &mut thing.y_alignment)?;
        },
        // -AJA- 2007/10/16
        "MODEL_SKIN" => reader.read_integer(value, &mut thing.model_skin)?,
        "MODEL_SCALE" => thing.model_scale = reader.float(value)?,
        "MODEL_ASPECT" => thing.model_aspect = reader.float(value)?,
        "MODEL_BIAS" => thing.model_bias = reader.float(value)?,
        "BOUNCE_SPEED" => thing.bounce_speed = reader.float(value)?,
        "BOUNCE_UP" => thing.bounce_up = reader.float(value)?,
        "SIGHT_SLOPE" => thing.sight_slope = reader.slope(value)?,
        "SIGHT_ANGLE" => thing.sight_angle = reader.angle(value)?,
        "RIDE_FRICTION" => thing.ride_friction = reader.float(value)?,
        "BOBBING" => thing.bobbing = reader.percent(value)?,
        "IMMUNITY_CLASS" => thing.immunity = class_set(value),
        "RESISTANCE_CLASS" => thing.resistance = class_set(value),
        "RESISTANCE_MULTIPLY" => thing.resist_multiply = reader.float(value)?,
        "RESISTANCE_PAINCHANCE" => thing.resist_pain_chance = reader.percent(value)?,
        // -AJA- 2005/05/15
        "GHOST_CLASS" => thing.ghost = class_set(value),
        "SHADOW_TRANSLUCENCY" => thing.shadow_translucency = reader.percent(value)?,
        "LUNG_CAPACITY" => reader.read_time(value, &mut thing.lung_capacity)?,
        "GASP_START" => reader.read_time(value, &mut thing.gasp_start)?,
        "EXPLODE_RADIUS" => thing.explode_radius = reader.float(value)?,
        // -AJA- 2004/11/15
        "RELOAD_SHOTS" => reader.read_integer(value, &mut thing.reload_shots)?,
        // -AJA- 2007/08/19
        "GLOW_TYPE" => {
            let message = "DDF_MobjGetGlowType: Unknown glow type";
            reader.choice(value, GLOWS, message, &mut thing.glow)?;
        },
        // -AJA- 2007/08/22
        "ARMOUR_PROTECTION" => thing.armour_protect = reader.percent(value)?,
        // -AJA- 2007/08/22
        "ARMOUR_DEPLETION" => thing.armour_deplete = reader.any_percent(value)?,
        // -AJA- 2007/08/22
        "ARMOUR_CLASS" => thing.armour_class = class_set(value),
        // -AJA- backwards compatibility cruft...
        "EXPLOD_DAMAGE" | "EXPLOSION_DAMAGE" | "EXPLOD_DAMAGERANGE" => {
            thing.explode_damage.nominal = reader.float(value)?;
        },
    })
}

/// Compares info the the entries in special flag lists.
/// If found, apply attributes for it to current mobj (`DDF_MobjGetSpecial`).
fn set_special(
    thing: &mut ThingType,
    text: &str,
    reader: &ValueReader,
) -> Result<(), SourceProblem> {
    // handle the "INVISIBLE" tag
    if same_name(text, "INVISIBLE") {
        thing.translucency = 0.0;
        return Ok(());
    }
    // handle the "NOSHADOW" tag
    if same_name(text, "NOSHADOW") {
        thing.shadow_translucency = 0.0;
        return Ok(());
    }
    // the "MISSILE" tag needs special treatment, since it sets both
    // normal flags & extended flags.
    if same_name(text, "MISSILE") {
        thing.flags.set(ThingFlags::MISSILE, true);
        let extended = ExtendedFlags::CROSS_LINES.and(ExtendedFlags::NO_FRICTION);
        thing.extended_flags.set(extended, true);
        return Ok(());
    }
    if let Some(change) = find_flag(text, SPECIALS) {
        let (flag, on) = flag_and_state(change);
        thing.flags.set(flag, on);
    } else if let Some(change) = find_flag(text, EXTENDED_SPECIALS) {
        // wasn't a normal special.  Try the extended ones...
        let (flag, on) = flag_and_state(change);
        thing.extended_flags.set(flag, on);
    } else if let Some(change) = find_flag(text, HYPER_SPECIALS) {
        // -AJA- 2004/08/25: Try the hyper specials...
        let (flag, on) = flag_and_state(change);
        thing.hyper_flags.set(flag, on);
    } else {
        reader.tolerate(format!("DDF_MobjGetSpecial: Unknown special '{text}'"))?;
    }
    Ok(())
}

fn flag_and_state<T>(change: FlagChange<T>) -> (T, bool) {
    match change {
        FlagChange::Set(flag) => (flag, true),
        // `find_flag` does not return `LeaveToUser`.
        FlagChange::Clear(flag) | FlagChange::LeaveToUser(flag) => (flag, false),
    }
}

/// Parse a single benefit and update the benefit list accordingly.  If
/// the type/subtype are not in the list, add a new entry, otherwise
/// just modify the existing entry (`DDF_MobjGetBenefit`).
///
/// `effects` are those of the same thing.
fn add_benefit(
    list: &mut SharedList<Benefit>,
    effects: &mut SharedList<PickupEffect>,
    notes: &mut ThingNotes,
    text: &str,
    reader: &ValueReader,
) -> Result<(), SourceProblem> {
    let weapons = &reader.definitions().weapons;
    let Some(read) = read_benefit(text, weapons, &|message| reader.tolerate(message))? else {
        return Ok(());
    };
    let fist = weapons.iter().find(|weapon| same_name(&weapon.name, "FIST"));
    if let Some(fist) = fist.filter(|_| read.needs_fist) {
        add_effect(effects, notes, PickupEffect::SwitchWeapon(Some(fist.name.clone())), reader);
        add_effect(effects, notes, PickupEffect::KeepPowerup(Powerup::Berserk), reader);
    }

    // `BenefitAdd`
    let benefit = read.benefit;
    notes.name_list(list, reader);
    // check if this benefit overrides a previous one
    let is_same = |old: &&mut Benefit| {
        !matches!(old.kind, BenefitKind::Weapon(_)) && old.kind == benefit.kind
    };
    match list.items.iter_mut().find(is_same) {
        Some(old) => *old = benefit,
        // nope, create a new one and link it onto the _TAIL_
        None => list.items.push(benefit),
    }
    notes.changed_benefits.push(list.clone());
    Ok(())
}

/// `AddPickupEffect`
fn add_effect(
    list: &mut SharedList<PickupEffect>,
    notes: &mut ThingNotes,
    effect: PickupEffect,
    reader: &ValueReader,
) {
    notes.name_list(list, reader);
    list.items.push(effect);
    notes.changed_effects.push(list.clone());
}

/// Parse a single effect and add it to the effect list accordingly.
/// No merging is done (`DDF_MobjGetPickupEffect`).
fn read_effect(
    text: &str,
    reader: &ValueReader,
) -> Result<Option<PickupEffect>, SourceProblem> {
    let Some(text) = BenefitText::read(text, &|message| reader.tolerate(message))? else {
        return Ok(None);
    };
    let slot_exists = |slot: &i32| (0..EFFECT_SLOTS).contains(slot);
    // Missing numbers have a random value in C++.
    let (value, limit) = (text.value.unwrap_or(0.0), text.limit.unwrap_or(0.0));
    let effect = if same_name("SCREEN_EFFECT", text.name) {
        // `BA_ParseScreenEffect`
        let slot = to_integer(value);
        if !slot_exists(&slot) {
            return Err(reader.problem(format!("SCREEN_EFFECT: bad FX slot #{slot}")));
        }
        if limit <= 0.0 {
            return Err(reader.problem(format!("SCREEN_EFFECT: bad time value: {limit:.2}")));
        }
        PickupEffect::Screen { slot, time: limit }
    } else if same_name("SWITCH_WEAPON", text.name) {
        // `BA_ParseSwitchWeapon`
        if text.parameter.is_empty() {
            return Err(reader.problem("SWITCH_WEAPON: missing weapon name !"));
        }
        let weapons = &reader.definitions().weapons;
        let weapon = weapons.iter().find(|weapon| same_name(&weapon.name, text.parameter));
        PickupEffect::SwitchWeapon(weapon.map(|weapon| weapon.name.clone()))
    } else if same_name("KEEP_POWERUP", text.name) {
        // `BA_ParseKeepPowerup`
        if text.parameter.is_empty() {
            return Err(reader.problem("KEEP_POWERUP: missing powerup name !"));
        }
        if !same_name(text.parameter, "BERSERK") {
            let message = format!("KEEP_POWERUP: {} is not supported", text.parameter);
            return Err(reader.problem(message));
        }
        PickupEffect::KeepPowerup(Powerup::Berserk)
    } else if let Some((position, _)) = find_powerup(text.name) {
        // secondly, try the powerups
        //
        // `BA_ParsePowerupEffect`
        let slot = to_integer(value);
        if !slot_exists(&slot) {
            return Err(reader.problem(format!("POWERUP_EFFECT: bad FX slot #{position}")));
        }
        PickupEffect::Powerup { powerup: EFFECT_POWERUPS[position], slot }
    } else {
        let message = format!("Unknown/Malformed benefit effect: {}", text.name);
        return Err(reader.problem(message));
    };
    Ok(Some(effect))
}

/// The powerups for which the effects of the names `POWERUP_INVULNERABLE`,
/// `POWERUP_BARE_BERSERK`, `POWERUP_BERSERK` and so on are shown.  From the third
/// one on they are wrong, because C++ uses the position of the name as the number
/// of the powerup.  See number 17 in `docs/observed-bugs.md`.
const EFFECT_POWERUPS: [Powerup; 10] = [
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

/// `dlight_commands`
fn set_light(
    light: &mut DynamicLight,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        // `DDF_MobjGetDLight`
        "TYPE" => match find_choice(value, LIGHTS) {
            Some(kind) => light.kind = kind,
            None => reader.tolerate(format!("Unknown dlight type '{value}'"))?,
        },
        "GRAPHIC" => light.shape = value.to_owned(),
        // backwards compatibility
        "RADIUS" | "INTENSITY" => light.radius = reader.float(value)?,
        "COLOUR" => light.colour = reader.colour(value)?,
        "HEIGHT" => light.height = reader.percent(value)?,
        "LEAKY" => light.leaky = reader.boolean(value)?,
    })
}

/// `weakness_commands`
fn set_weakness(
    weakness: &mut Weakness,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        "CLASS" => weakness.classes = class_set(value),
        "HEIGHTS" => weakness.height = percent_range(value, reader)?,
        "ANGLES" => weakness.angle = angle_range(value, reader)?,
        "MULTIPLY" => weakness.multiply = reader.float(value)?,
        "PAINCHANCE" => weakness.pain_chance = reader.percent(value)?,
    })
}

/// `DDF_MobjGetPercentRange`
fn percent_range(text: &str, reader: &ValueReader) -> Result<[f32; 2], SourceProblem> {
    let mut scanner = Scanner::new(text);
    let low = scanner.float();
    let high = scanner.character('%').exact_character(':').float();
    let Some((low, high)) = low.zip(high) else {
        return Err(reader.problem(format!("Bad percentage range: {text}")));
    };
    if low / 100.0 > high / 100.0 {
        return Err(reader.problem(format!("Bad percent range (low > high) : {text}")));
    }
    Ok([low / 100.0, high / 100.0])
}

/// `DDF_MobjGetAngleRange`
fn angle_range(text: &str, reader: &ValueReader) -> Result<[Angle; 2], SourceProblem> {
    let mut scanner = Scanner::new(text);
    let low = scanner.float();
    let high = scanner.exact_character(':').float();
    let Some((low, high)) = low.zip(high) else {
        return Err(reader.problem(format!("Bad angle range: {text}")));
    };
    let convert = |degrees: f32| {
        if to_integer(degrees) == 360 {
            return Ok(Angle::from_degrees(359.5));
        }
        if degrees > 360.0 {
            let message = format!("Angle '{degrees:.1}' too large (must be less than 360)");
            return Err(reader.problem(message));
        }
        Ok(Angle::from_degrees(degrees))
    };
    Ok([convert(low)?, convert(high)?])
}
