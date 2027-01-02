//! Copies the scripts which `edge-rts` has read into the ones which the C++ code uses.
//!
//! Scripts are needed until the program ends, and so is everything which is allocated
//! here with `new_object`.
//!
//! This module disappears when nothing uses the structures of C++ any more.

use std::ffi::{c_char, c_int, c_void};
use std::ptr::{null, null_mut};

use edge_core::domain::{
    Benefit, Condition, ConditionKind, RadScript, RadScriptAction, RadScriptMap, RadScriptState,
    ScriptHeight, ScriptReference, SectorReference, SharedList, TexturePart, ThingReference, Tip,
    TipContent, TipProperties,
};
use edge_parse::domain::to_integer;

use crate::def_export::{Exporter, lump, new_object, new_text, sound};
use crate::play::ddf::thing::{
    ARMOUR_Total, COND_Action1, COND_Action2, COND_Ammo, COND_Armour, COND_Attacking,
    COND_Crouching, COND_Health, COND_Jumping, COND_Key, COND_Powerup, COND_Rampaging,
    COND_Swimming, COND_Using, COND_Walking, COND_Weapon, benefit_sub, condition_check_t,
};
use crate::play::rad_act::*;
use crate::play::rad_defs::*;
use crate::play::rad_trig::r_scripts;

type ActionFunction = unsafe extern "C" fn(*mut rad_trigger_t, *mut c_void);

unsafe extern "C" {
    fn RAD_ActTip(R: *mut rad_trigger_t, param: *mut c_void);
    fn RAD_ActTipProps(R: *mut rad_trigger_t, param: *mut c_void);
    fn RAD_ActShowMenu(R: *mut rad_trigger_t, param: *mut c_void);
    fn RAD_ActMenuStyle(R: *mut rad_trigger_t, param: *mut c_void);
}

/// `ONFLOORZ`
const ONFLOORZ: f32 = i32::MIN as f32;
/// `ONCEILINGZ`
const ONCEILINGZ: f32 = i32::MAX as f32;

// SAFETY, for this module: everything was allocated here or by `Exporter`, and is never
// freed.  Nothing else uses it yet, because this runs during the startup, on the main
// thread.

/// Copies all scripts.  Must be called once, after all definitions were copied.
pub fn export_scripts(maps: &[RadScriptMap], mut exporter: Exporter) {
    for map in maps {
        for script in &map.scripts {
            let new = new_script(&map.name, script, &mut exporter);
            // link it in.  The newest one is the first.
            unsafe {
                (*new).next = r_scripts;
                if !r_scripts.is_null() {
                    (*r_scripts).prev = new;
                }
                r_scripts = new;
            }
        }
    }
}

fn new_script(map: &str, model: &RadScript, exporter: &mut Exporter) -> *mut rad_script_t {
    let states: Vec<_> = model
        .states
        .iter()
        .map(|s| new_state(s, exporter))
        .collect();
    for pair in states.windows(2) {
        unsafe {
            (*pair[0]).next = pair[1];
            (*pair[1]).prev = pair[0];
        }
    }
    let (path_event_label, path_event_offset) = match &model.path_event {
        Some(event) => (new_text(&event.label), event.offset),
        None => (null_mut(), 0),
    };
    new_object(rad_script_t {
        next: null_mut(),
        prev: null_mut(),
        mapid: new_text(map),
        appear: model.appear.bits() as c_int,
        min_players: model.min_players,
        max_players: model.max_players,
        x: model.x,
        y: model.y,
        z: model.z,
        rad_x: model.radius_x,
        rad_y: model.radius_y,
        rad_z: model.radius_z.unwrap_or(-1.0),
        script_name: optional_text(model.name.as_ref()),
        tag: model.tag,
        absolute_req_players: model.absolute_required_players,
        tagged_disabled: model.tagged_disabled,
        tagged_use: model.tagged_use,
        tagged_independent: model.tagged_independent,
        tagged_immediate: model.tagged_immediate,
        repeat_count: model.repeat_count.unwrap_or(-1),
        repeat_delay: model.repeat_delay,
        boss_trig: new_on_death(model),
        height_trig: new_on_height(model),
        cond_trig: new_conditions(&model.conditions, exporter),
        next_in_path: new_path(model),
        next_path_total: model.next_in_path.len() as c_int,
        path_event_label,
        path_event_offset,
        first_state: states.first().copied().unwrap_or(null_mut()),
        last_state: states.last().copied().unwrap_or(null_mut()),
        crc: RAD_ComputeScriptCRC(model),
    })
}

fn optional_text(text: Option<&String>) -> *mut c_char {
    text.map_or(null_mut(), |text| new_text(text))
}

/// Null for the texts which are missing.
fn texts<const COUNT: usize>(list: &[String]) -> [*mut c_char; COUNT] {
    std::array::from_fn(|i| optional_text(list.get(i)))
}

/// The name of a thing, or null and its number.
fn thing_reference(thing: &ThingReference) -> (*mut c_char, c_int) {
    match thing {
        ThingReference::Name(name) => (new_text(name), 0),
        ThingReference::Number(number) => (null_mut(), *number),
        ThingReference::Any => (null_mut(), -1),
    }
}

fn height(height: ScriptHeight) -> f32 {
    match height {
        ScriptHeight::Floor => ONFLOORZ,
        ScriptHeight::Ceiling => ONCEILINGZ,
        ScriptHeight::At(z) => z,
    }
}

// The lists of conditions have the last one in the text first, as in C++.

fn new_on_death(script: &RadScript) -> *mut s_ondeath_t {
    script.on_death.iter().fold(null_mut(), |next, model| {
        let (thing_name, thing_type) = thing_reference(&model.thing);
        new_object(s_ondeath_t {
            next,
            thing_name,
            thing_type,
            threshhold: model.threshold,
            cached_info: null(),
        })
    })
}

fn new_on_height(script: &RadScript) -> *mut s_onheight_t {
    script.on_height.iter().fold(null_mut(), |next, model| {
        new_object(s_onheight_t {
            next,
            is_ceil: model.is_ceiling,
            z1: model.low,
            z2: model.high,
            sec_num: model.sector,
            cached_sector: null_mut(),
        })
    })
}

fn new_conditions(conditions: &[Condition], exporter: &Exporter) -> *mut condition_check_t {
    conditions.iter().fold(null_mut(), |next, model| {
        let number = |kind, number| (kind, benefit_sub { r#type: number });
        let (cond_type, sub) = match &model.kind {
            ConditionKind::Health => number(COND_Health, 0),
            ConditionKind::Armour(None) => number(COND_Armour, ARMOUR_Total),
            ConditionKind::Armour(Some(armour)) => number(COND_Armour, *armour as c_int),
            ConditionKind::Key(keys) => number(COND_Key, keys.bits() as c_int),
            ConditionKind::Weapon(name) => {
                let weap = exporter.weapon(Some(name));
                (COND_Weapon, benefit_sub { weap })
            }
            ConditionKind::Powerup(powerup) => number(COND_Powerup, *powerup as c_int),
            ConditionKind::Ammo(ammo) => number(COND_Ammo, *ammo as c_int),
            ConditionKind::Jumping => number(COND_Jumping, 0),
            ConditionKind::Crouching => number(COND_Crouching, 0),
            ConditionKind::Swimming => number(COND_Swimming, 0),
            ConditionKind::Attacking => number(COND_Attacking, 0),
            ConditionKind::Rampaging => number(COND_Rampaging, 0),
            ConditionKind::Using => number(COND_Using, 0),
            ConditionKind::Action1 => number(COND_Action1, 0),
            ConditionKind::Action2 => number(COND_Action2, 0),
            ConditionKind::Walking => number(COND_Walking, 0),
        };
        new_object(condition_check_t {
            next,
            negate: model.negate,
            cond_type,
            sub,
            amount: model.amount,
        })
    })
}

/// The model already has the order of C++.
fn new_path(script: &RadScript) -> *mut rts_path_t {
    script
        .next_in_path
        .iter()
        .rev()
        .fold(null_mut(), |next, name| {
            new_object(rts_path_t {
                next,
                name: new_text(name),
                cached_scr: null_mut(),
            })
        })
}

fn new_state(model: &RadScriptState, exporter: &mut Exporter) -> *mut rts_state_t {
    let (action, param) = match &model.action {
        Some(action) => new_action(action, exporter),
        None => (RAD_ActNOP as ActionFunction, null_mut()),
    };
    new_object(rts_state_t {
        next: null_mut(),
        prev: null_mut(),
        tics: model.tics,
        action: Some(action),
        param,
        label: optional_text(model.label.as_ref()),
    })
}

fn new_param<T>(param: T) -> *mut c_void {
    new_object(param).cast()
}

/// The function of an action, and its parameter.
fn new_action(model: &RadScriptAction, exporter: &mut Exporter) -> (ActionFunction, *mut c_void) {
    match model {
        RadScriptAction::Tip(tip) => (RAD_ActTip, new_param(new_tip(tip))),
        RadScriptAction::TipProperties(tip) => {
            (RAD_ActTipProps, new_param(new_tip_properties(tip)))
        }
        RadScriptAction::SpawnThing(spawn) => {
            let (thing_name, thing_type) = thing_reference(&spawn.thing);
            let param = s_thing_t {
                x: spawn.x,
                y: spawn.y,
                z: height(spawn.z),
                angle: spawn.angle.0,
                slope: spawn.slope,
                tag: spawn.tag,
                appear: spawn.appear.bits() as c_int,
                thing_name,
                thing_type,
                ambush: spawn.ambush,
                spawn_effect: spawn.spawn_effect,
            };
            (RAD_ActSpawnThing, new_param(param))
        }
        &RadScriptAction::DamagePlayers { amount } => {
            let param = s_damagep_t {
                damage_amount: amount,
            };
            (RAD_ActDamagePlayers, new_param(param))
        }
        &RadScriptAction::HealPlayers { amount, limit } => {
            let param = s_healp_t {
                limit,
                heal_amount: amount,
            };
            (RAD_ActHealPlayers, new_param(param))
        }
        &RadScriptAction::ArmourPlayers {
            kind,
            amount,
            limit,
        } => {
            let param = s_armour_t {
                r#type: kind as c_int,
                limit,
                armour_amount: amount,
            };
            (RAD_ActArmourPlayers, new_param(param))
        }
        RadScriptAction::BenefitPlayers { benefit, lose } => {
            let list: SharedList<Benefit> = SharedList {
                items: benefit.iter().cloned().collect(),
                id: None,
            };
            let param = s_benefit_t {
                benefit: exporter.benefits(&list),
                lose_it: *lose,
            };
            (RAD_ActBenefitPlayers, new_param(param))
        }
        RadScriptAction::DamageMonsters { thing, tag, amount } => {
            let (thing_name, thing_type) = thing_reference(thing);
            let param = s_damage_monsters_t {
                thing_name,
                thing_type,
                thing_tag: *tag,
                damage_amount: *amount,
            };
            (RAD_ActDamageMonsters, new_param(param))
        }
        RadScriptAction::ThingEvent { thing, tag, label } => {
            let (thing_name, thing_type) = thing_reference(thing);
            let param = s_thing_event_t {
                thing_name,
                thing_type,
                thing_tag: *tag,
                label: new_text(&label.label),
                offset: label.offset,
            };
            (RAD_ActThingEvent, new_param(param))
        }
        &RadScriptAction::Skill {
            skill,
            respawn,
            fast_monsters,
        } => {
            let param = s_skill_t {
                skill,
                respawn,
                fastmonsters: fast_monsters,
            };
            (RAD_ActSkill, new_param(param))
        }
        RadScriptAction::GotoMap { map, skip_all } => {
            let param = s_gotomap_t {
                map_name: new_text(map),
                skip_all: *skip_all,
                is_hub: false,
                tag: 0,
            };
            (RAD_ActGotoMap, new_param(param))
        }
        RadScriptAction::HubExit { map, tag } => {
            let param = s_gotomap_t {
                map_name: new_text(map),
                skip_all: false,
                is_hub: true,
                tag: *tag,
            };
            (RAD_ActGotoMap, new_param(param))
        }
        &RadScriptAction::ExitLevel { tics, secret } => {
            let param = s_exit_t {
                exittime: tics,
                is_secret: secret,
            };
            (RAD_ActExitLevel, new_param(param))
        }
        RadScriptAction::PlaySound {
            sound: name,
            x,
            y,
            z,
            boss_man,
        } => {
            let param = s_sound_t {
                kind: if *boss_man {
                    PSOUND_BossMan
                } else {
                    PSOUND_Normal
                },
                x: *x,
                y: *y,
                z: height(*z),
                sfx: sound(name.as_ref()),
            };
            (RAD_ActPlaySound, new_param(param))
        }
        RadScriptAction::KillSound => (RAD_ActKillSound, null_mut()),
        &RadScriptAction::ChangeMusic { number, looping } => {
            let param = s_music_t {
                playnum: number,
                looping,
            };
            (RAD_ActChangeMusic, new_param(param))
        }
        &RadScriptAction::MoveSector {
            sector,
            is_ceiling,
            relative,
            value,
        } => {
            let (tag, secnum) = sector_reference(sector);
            let param = s_movesector_t {
                tag,
                secnum,
                is_ceiling,
                relative,
                value,
            };
            (RAD_ActMoveSector, new_param(param))
        }
        &RadScriptAction::LightSector {
            sector,
            relative,
            value,
        } => {
            let (tag, secnum) = sector_reference(sector);
            let param = s_lightsector_t {
                tag,
                secnum,
                relative,
                value,
            };
            (RAD_ActLightSector, new_param(param))
        }
        RadScriptAction::EnableScript { script, disable } => {
            let (script_name, tag) = match script {
                ScriptReference::Name(name) => (new_text(name), 0),
                ScriptReference::Tag(tag) => (null_mut(), *tag),
            };
            let param = s_enabler_t {
                script_name,
                tag,
                new_disabled: *disable,
            };
            (RAD_ActEnableScript, new_param(param))
        }
        &RadScriptAction::ActivateLinetype { line_type, tag } => {
            let param = s_lineactivator_t {
                typenum: line_type,
                tag,
            };
            (RAD_ActActivateLinetype, new_param(param))
        }
        &RadScriptAction::UnblockLines { tag } => {
            (RAD_ActUnblockLines, new_param(s_lineunblocker_t { tag }))
        }
        &RadScriptAction::BlockLines { tag } => {
            (RAD_ActBlockLines, new_param(s_lineunblocker_t { tag }))
        }
        RadScriptAction::Jump { label, chance } => {
            let param = s_jump_t {
                label: new_text(label),
                cache_state: null_mut(),
                random_chance: *chance,
            };
            (RAD_ActJump, new_param(param))
        }
        RadScriptAction::Sleep => (RAD_ActSleep, null_mut()),
        RadScriptAction::Retrigger => (RAD_ActRetrigger, null_mut()),
        RadScriptAction::ChangeTexture(change) => {
            let param = s_changetex_t {
                what: changetex_type_e(change.what),
                texname: lump(&change.texture),
                tag: change.tag,
                subtag: change.subtag,
            };
            (RAD_ActChangeTex, new_param(param))
        }
        RadScriptAction::ShowMenu {
            use_ldf,
            title,
            options,
        } => {
            let param = s_show_menu_t {
                use_ldf: *use_ldf,
                title: new_text(title),
                options: texts(options),
            };
            (RAD_ActShowMenu, new_param(param))
        }
        RadScriptAction::MenuStyle { style } => {
            let param = s_menu_style_t {
                style: new_text(style),
            };
            (RAD_ActMenuStyle, new_param(param))
        }
        RadScriptAction::JumpOn { labels } => {
            let param = s_jump_on_t {
                labels: texts(labels),
            };
            (RAD_ActJumpOn, new_param(param))
        }
        RadScriptAction::WaitUntilDead { tag, monsters } => {
            let param = s_wait_until_dead_t {
                tag: *tag,
                mon_names: texts(monsters),
            };
            (RAD_ActWaitUntilDead, new_param(param))
        }
    }
}

fn new_tip(model: &Tip) -> s_tip_t {
    let mut tip = s_tip_t {
        tip_text: null_mut(),
        tip_ldf: null_mut(),
        tip_graphic: null_mut(),
        display_time: model.display_time,
        playsound: model.play_sound,
        gfx_scale: 1.0,
    };
    match &model.content {
        TipContent::Text(text) => tip.tip_text = new_text(text),
        TipContent::Ldf(name) => tip.tip_ldf = new_text(name),
        TipContent::Graphic { name, scale } => {
            tip.tip_graphic = new_text(name);
            tip.gfx_scale = *scale;
        }
    }
    tip
}

fn new_tip_properties(model: &TipProperties) -> s_tip_prop_t {
    s_tip_prop_t {
        slot_num: model.slot.unwrap_or(-1),
        x_pos: model.x.unwrap_or(-1.0),
        y_pos: model.y.unwrap_or(-1.0),
        left_just: model.left_aligned.map_or(-1, c_int::from),
        color_name: optional_text(model.colour.as_ref()),
        translucency: model.translucency.unwrap_or(-1.0),
        time: model.time,
    }
}

/// The tag and the number of a sector.
fn sector_reference(sector: SectorReference) -> (c_int, c_int) {
    match sector {
        SectorReference::Tag(tag) => (tag, 0),
        SectorReference::Number(number) => (0, number),
    }
}

#[allow(non_snake_case)]
fn changetex_type_e(part: TexturePart) -> c_int {
    match part {
        TexturePart::RightUpper => CHTEX_RightUpper,
        TexturePart::RightMiddle => CHTEX_RightMiddle,
        TexturePart::RightLower => CHTEX_RightLower,
        TexturePart::LeftUpper => CHTEX_LeftUpper,
        TexturePart::LeftMiddle => CHTEX_LeftMiddle,
        TexturePart::LeftLower => CHTEX_LeftLower,
        TexturePart::Sky => CHTEX_Sky,
        TexturePart::Floor => CHTEX_Floor,
        TexturePart::Ceiling => CHTEX_Ceiling,
    }
}

/// A checksum of some fields.  A savegame has it to find the script of a trigger.
#[allow(non_snake_case)]
fn RAD_ComputeScriptCRC(script: &RadScript) -> u32 {
    let mut crc = crc32_c::new();

    // Note: the mapid doesn't belong in the CRC

    if let Some(name) = &script.name {
        for c in name.chars() {
            crc.add_byte(c as u32 as u8);
        }
    }

    crc.add_int(script.tag);
    crc.add_int(script.appear.bits() as i32);
    crc.add_int(script.min_players);
    crc.add_int(script.max_players);
    crc.add_int(script.repeat_count.unwrap_or(-1));

    crc.add_int(I_ROUND(script.x));
    crc.add_int(I_ROUND(script.y));
    crc.add_int(I_ROUND(script.z));
    crc.add_int(I_ROUND(script.radius_x));
    crc.add_int(I_ROUND(script.radius_y));
    crc.add_int(I_ROUND(script.radius_z.unwrap_or(-1.0)));

    // lastly handle miscellaneous parts

    let flags = [
        script.tagged_disabled,
        script.tagged_use,
        script.tagged_independent,
        script.tagged_immediate,
        !script.on_death.is_empty(),
        !script.on_height.is_empty(),
        !script.conditions.is_empty(),
        !script.next_in_path.is_empty(),
    ];
    let bits = flags.iter().enumerate();
    crc.add_int(bits.map(|(bit, &flag)| i32::from(flag) << bit).sum());

    // Q/ add in states ?
    // A/ Nah.
    crc.crc
}

#[allow(non_snake_case)]
fn I_ROUND(x: f32) -> i32 {
    to_integer(if x < 0.0 { x - 0.5 } else { x + 0.5 })
}

/// `epi::crc32_c`
#[allow(non_camel_case_types)]
struct crc32_c {
    crc: u32,
}

impl crc32_c {
    fn new() -> crc32_c {
        crc32_c { crc: 1 }
    }

    fn add_byte(&mut self, data: u8) {
        let s1 = ((self.crc & 0xFFFF) + u32::from(data)) % 65521;
        let s2 = (((self.crc >> 16) & 0xFFFF) + s1) % 65521;
        self.crc = (s2 << 16) | s1;
    }

    fn add_int(&mut self, value: i32) {
        for byte in value.to_be_bytes() {
            self.add_byte(byte);
        }
    }
}
