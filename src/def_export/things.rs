//! Things, attacks and weapons.

use std::ffi::c_int;
use std::ptr::null_mut;

use edge_core::domain::{
    Benefit, BenefitKind, Damage, DynamicLight, LabelOffset, PickupEffect, SharedList, ThingType,
};

use super::{
    Exporter, add_states, bridge_new_attack_thing, bridge_new_thing, new_object, new_text, rgb,
    set_text, sound, state, thing,
};
use crate::play::ddf::thing::{
    AM_NoAmmo, BENEFIT_Ammo, BENEFIT_AmmoLimit, BENEFIT_Armour, BENEFIT_Health, BENEFIT_Key,
    BENEFIT_Powerup, BENEFIT_Weapon, PUFX_KeepPowerup, PUFX_PowerupEffect, PUFX_ScreenEffect,
    PUFX_SwitchWeapon, benefit_sub, benefit_t, damage_c, dlight_info_c, label_offset_c, mobjtype_c,
    pickup_effect_c, weakness_info_c,
};

impl Exporter<'_> {
    pub(super) unsafe fn export_things(&mut self) {
        // a thing can name one which comes later
        let things = self.definitions.things.iter();
        let things: Vec<_> = things.map(|model| (model, bridge_new_thing())).collect();
        for &(model, def) in &things {
            unsafe { self.export_thing(def, model) };
        }
        // lookup references
        for (model, def) in things {
            unsafe {
                (*def).dropitem = thing(&model.drop_item);
                (*def).blood = thing(&model.blood);
                (*def).respawneffect = thing(&model.respawn_effect);
                (*def).spitspot = thing(&model.spit_spot);
            }
        }
    }

    unsafe fn export_thing(&mut self, def: *mut mobjtype_c, model: &ThingType) {
        unsafe {
            set_text(&raw mut (*def).name, &model.name);
            (*def).number = model.number;

            add_states(&raw mut (*def).state_grp, &model.states);
            (*def).spawn_state = state(model.spawn_state);
            (*def).idle_state = state(model.idle_state);
            (*def).chase_state = state(model.chase_state);
            (*def).pain_state = state(model.pain_state);
            (*def).missile_state = state(model.missile_state);
            (*def).melee_state = state(model.melee_state);
            (*def).death_state = state(model.death_state);
            (*def).overkill_state = state(model.overkill_state);
            (*def).raise_state = state(model.raise_state);
            (*def).res_state = state(model.resurrect_state);
            (*def).meander_state = state(model.meander_state);
            (*def).bounce_state = state(model.bounce_state);
            (*def).touch_state = state(model.touch_state);
            (*def).gib_state = state(model.gib_state);
            (*def).reload_state = state(model.reload_state);

            (*def).reactiontime = model.reaction_time;
            (*def).painchance = model.pain_chance;
            (*def).spawnhealth = model.spawn_health;
            (*def).speed = model.speed;
            (*def).float_speed = model.float_speed;
            (*def).radius = model.radius;
            (*def).height = model.height;
            (*def).step_size = model.step_size;
            (*def).mass = model.mass;

            (*def).flags = model.flags.bits() as c_int;
            (*def).extendedflags = model.extended_flags.bits() as c_int;
            (*def).hyperflags = model.hyper_flags.bits() as c_int;

            export_damage(&raw mut (*def).explode_damage, &model.explode_damage);
            (*def).explode_radius = model.explode_radius;
            (*def).lose_benefits = self.benefits(&model.lose_benefits);
            (*def).pickup_benefits = self.benefits(&model.pickup_benefits);
            (*def).pickup_effects = self.pickup_effects(&model.pickup_effects);
            let message = model.pickup_message.as_ref();
            (*def).pickup_message = message.map_or(null_mut(), |text| new_text(text));
            (*def).initial_benefits = self.benefits(&model.initial_benefits);

            (*def).castorder = model.cast_order;
            set_text(&raw mut (*def).cast_title, &model.cast_title);
            (*def).respawntime = model.respawn_time;
            (*def).translucency = model.translucency;
            (*def).minatkchance = model.min_attack_chance;
            (*def).palremap = self.colourmap(model.palette_remap.as_ref());

            (*def).jump_delay = model.jump_delay;
            (*def).jumpheight = model.jump_height;
            (*def).crouchheight = model.crouch_height;
            (*def).viewheight = model.view_height;
            (*def).shotheight = model.shot_height;
            (*def).maxfall = model.max_fall;
            (*def).fast = model.fast;
            (*def).scale = model.scale;
            (*def).aspect = model.aspect;
            (*def).bounce_speed = model.bounce_speed;
            (*def).bounce_up = model.bounce_up;
            (*def).sight_slope = model.sight_slope;
            (*def).sight_angle = model.sight_angle.0;
            (*def).ride_friction = model.ride_friction;
            (*def).shadow_trans = model.shadow_translucency;

            (*def).seesound = sound(model.see_sound.as_ref());
            (*def).attacksound = sound(model.attack_sound.as_ref());
            (*def).painsound = sound(model.pain_sound.as_ref());
            (*def).deathsound = sound(model.death_sound.as_ref());
            (*def).overkill_sound = sound(model.overkill_sound.as_ref());
            (*def).activesound = sound(model.active_sound.as_ref());
            (*def).walksound = sound(model.walk_sound.as_ref());
            (*def).jump_sound = sound(model.jump_sound.as_ref());
            (*def).noway_sound = sound(model.no_way_sound.as_ref());
            (*def).oof_sound = sound(model.oof_sound.as_ref());
            (*def).gasp_sound = sound(model.gasp_sound.as_ref());

            (*def).fuse = model.fuse;
            (*def).reload_shots = model.reload_shots;
            (*def).armour_protect = model.armour_protect;
            (*def).armour_deplete = model.armour_deplete;
            (*def).armour_class = model.armour_class.0;
            (*def).side = model.side.0;
            (*def).playernum = model.player_number;
            (*def).yalign = model.y_alignment as c_int;
            (*def).model_skin = model.model_skin;
            (*def).model_scale = model.model_scale;
            (*def).model_aspect = model.model_aspect;
            (*def).model_bias = model.model_bias;
            (*def).lung_capacity = model.lung_capacity;
            (*def).gasp_start = model.gasp_start;
            export_damage(&raw mut (*def).choke_damage, &model.choke_damage);
            (*def).bobbing = model.bobbing;
            (*def).immunity = model.immunity.0;
            (*def).resistance = model.resistance.0;
            (*def).ghost = model.ghost.0;
            (*def).resist_multiply = model.resist_multiply;
            (*def).resist_painchance = model.resist_pain_chance;

            (*def).closecombat = self.attack(model.close_attack.as_ref());
            (*def).rangeattack = self.attack(model.range_attack.as_ref());
            (*def).spareattack = self.attack(model.spare_attack.as_ref());

            for (i, light) in model.lights.iter().enumerate() {
                export_light(&raw mut (*def).dlight[i], light);
            }
            (*def).glow_type = model.glow as c_int;
            (*def).weak = weakness_info_c {
                height: model.weakness.height,
                angle: model.weakness.angle.map(|angle| angle.0),
                classes: model.weakness.classes.0,
                multiply: model.weakness.multiply,
                painchance: model.weakness.pain_chance,
            };

            set_text(&raw mut (*def).dropitem_ref, &model.drop_item);
            set_text(&raw mut (*def).blood_ref, &model.blood);
            set_text(&raw mut (*def).respawneffect_ref, &model.respawn_effect);
            set_text(&raw mut (*def).spitspot_ref, &model.spit_spot);
        }
    }

    /// Things which share a list in the models have the same list in C++, see number
    /// 14 in `docs/observed-bugs.md`.
    pub fn benefits(&mut self, list: &SharedList<Benefit>) -> *mut benefit_t {
        if let Some(&known) = list.id.and_then(|id| self.benefits.get(&id)) {
            return known;
        }
        let first = list.items.iter().rev().fold(null_mut(), |next, item| {
            let number = |kind, number| (kind, benefit_sub { r#type: number });
            let (kind, sub) = match &item.kind {
                BenefitKind::Ammo(ammo) => number(BENEFIT_Ammo, *ammo as c_int),
                BenefitKind::AmmoLimit(ammo) => number(BENEFIT_AmmoLimit, *ammo as c_int),
                BenefitKind::Weapon(name) => (
                    BENEFIT_Weapon,
                    benefit_sub {
                        weap: self.weapon(Some(name)),
                    },
                ),
                BenefitKind::Key(keys) => number(BENEFIT_Key, keys.bits() as c_int),
                BenefitKind::Health => number(BENEFIT_Health, 0),
                BenefitKind::Armour(armour) => number(BENEFIT_Armour, *armour as c_int),
                BenefitKind::Powerup(powerup) => number(BENEFIT_Powerup, *powerup as c_int),
            };
            new_object(benefit_t {
                next,
                r#type: kind,
                sub,
                amount: item.amount,
                limit: item.limit,
            })
        });
        if let Some(id) = list.id {
            self.benefits.insert(id, first);
        }
        first
    }

    fn pickup_effects(&mut self, list: &SharedList<PickupEffect>) -> *mut pickup_effect_c {
        if let Some(&known) = list.id.and_then(|id| self.pickup_effects.get(&id)) {
            return known;
        }
        let first = list.items.iter().rev().fold(null_mut(), |next, item| {
            let number = |number| benefit_sub { r#type: number };
            let (kind, sub, slot, time) = match item {
                &PickupEffect::Powerup { powerup, slot } => {
                    (PUFX_PowerupEffect, number(powerup as c_int), slot, 0.0)
                }
                &PickupEffect::Screen { slot, time } => (PUFX_ScreenEffect, number(0), slot, time),
                PickupEffect::SwitchWeapon(name) => {
                    let weap = self.weapon(name.as_ref());
                    (PUFX_SwitchWeapon, benefit_sub { weap }, 0, 0.0)
                }
                &PickupEffect::KeepPowerup(powerup) => {
                    (PUFX_KeepPowerup, number(powerup as c_int), 0, 0.0)
                }
            };
            new_object(pickup_effect_c {
                next,
                r#type: kind,
                sub,
                slot,
                time,
            })
        });
        if let Some(id) = list.id {
            self.pickup_effects.insert(id, first);
        }
        first
    }

    pub(super) unsafe fn export_attacks(&mut self) {
        let definitions = self.definitions;
        for (i, model) in definitions.attacks.iter().enumerate() {
            let def = self.attacks[i];
            unsafe {
                set_text(&raw mut (*def).name, &model.name);
                (*def).attackstyle = model.style as c_int;
                (*def).flags = model.flags.bits() as c_int;
                (*def).initsound = sound(model.attempt_sound.as_ref());
                (*def).sound = sound(model.engaged_sound.as_ref());
                (*def).accuracy_slope = model.accuracy_slope;
                (*def).accuracy_angle = model.accuracy_angle.0;
                (*def).xoffset = model.x_offset;
                (*def).yoffset = model.y_offset;
                (*def).angle_offset = model.angle_offset.0;
                (*def).slope_offset = model.slope_offset;
                (*def).trace_angle = model.trace_angle.0;
                (*def).assault_speed = model.assault_speed;
                (*def).height = model.height;
                (*def).range = model.range;
                (*def).count = model.count;
                (*def).tooclose = model.too_close;
                (*def).berserk_mul = model.berserk_multiply;
                export_damage(&raw mut (*def).damage, &model.damage);
                (*def).attack_class = model.class.0;
                (*def).objinitstate = state(model.initial_state);
                set_text(&raw mut (*def).objinitstate_ref, &model.spawned_state);
                (*def).notracechance = model.no_trace_chance;
                (*def).keepfirechance = model.keep_firing_chance;
                if let Some(model) = &model.thing {
                    let mobj = bridge_new_attack_thing();
                    self.export_thing(mobj, model);
                    (*def).atk_mobj = mobj;
                }
                (*def).spawnedobj = thing(&model.spawned_object);
                set_text(&raw mut (*def).spawnedobj_ref, &model.spawned_object);
                (*def).spawn_limit = model.spawn_limit;
                (*def).puff = thing(&model.puff);
                set_text(&raw mut (*def).puff_ref, &model.puff);
            }
        }
    }

    pub(super) unsafe fn export_weapons(&self) {
        for (model, &def) in self.definitions.weapons.iter().zip(&self.weapons) {
            unsafe {
                set_text(&raw mut (*def).name, &model.name);
                for (i, attack) in model.attacks.iter().enumerate() {
                    (*def).attack[i] = self.attack(attack.attack.as_ref());
                    (*def).ammo[i] = attack.ammo.map_or(AM_NoAmmo, |ammo| ammo as c_int);
                    (*def).ammopershot[i] = attack.ammo_per_shot;
                    (*def).clip_size[i] = attack.clip_size;
                    (*def).autofire[i] = attack.automatic;
                    (*def).attack_state[i] = state(attack.attack_state);
                    (*def).reload_state[i] = state(attack.reload_state);
                    (*def).discard_state[i] = state(attack.discard_state);
                    (*def).warmup_state[i] = state(attack.warmup_state);
                    (*def).flash_state[i] = state(attack.flash_state);
                    (*def).specials[i] = attack.special.bits() as c_int;
                }
                (*def).kick = model.kick;

                add_states(&raw mut (*def).state_grp, &model.states);
                (*def).up_state = state(model.up_state);
                (*def).down_state = state(model.down_state);
                (*def).ready_state = state(model.ready_state);
                (*def).empty_state = state(model.empty_state);
                (*def).idle_state = state(model.idle_state);
                (*def).crosshair = state(model.crosshair_state);
                (*def).zoom_state = state(model.zoom_state);

                (*def).no_cheat = model.no_cheat;
                (*def).autogive = model.auto_give;
                (*def).feedback = model.feedback;
                (*def).upgrade_weap = self.weapon(model.upgraded_weapon.as_ref());
                (*def).priority = model.priority;
                (*def).dangerous = model.dangerous;
                (*def).eject_attack = self.attack(model.eject_attack.as_ref());

                (*def).idle = sound(model.idle_sound.as_ref());
                (*def).engaged = sound(model.engaged_sound.as_ref());
                (*def).hit = sound(model.hit_sound.as_ref());
                (*def).start = sound(model.start_sound.as_ref());
                (*def).sound1 = sound(model.sound1.as_ref());
                (*def).sound2 = sound(model.sound2.as_ref());
                (*def).sound3 = sound(model.sound3.as_ref());

                (*def).nothrust = model.no_thrust;
                (*def).bind_key = model.bind_key;
                (*def).zoom_fov = model.zoom_fov.0;
                (*def).refire_inacc = model.refire_inaccurate;
                (*def).show_clip = model.show_clip;
                (*def).shared_clip = model.shared_clip;
                (*def).bobbing = model.bobbing;
                (*def).swaying = model.swaying;
                (*def).idle_wait = model.idle_wait;
                (*def).idle_chance = model.idle_chance;
                (*def).model_skin = model.model_skin;
                (*def).model_aspect = model.model_aspect;
                (*def).model_bias = model.model_bias;
                (*def).model_forward = model.model_forward;
                (*def).model_side = model.model_side;
            }
        }
    }
}

pub(super) unsafe fn export_damage(def: *mut damage_c, model: &Damage) {
    unsafe {
        (*def).nominal = model.nominal;
        (*def).linear_max = model.linear_max;
        (*def).error = model.error;
        (*def).delay = model.delay;
        set_text(&raw mut (*def).obituary, &model.obituary);
        export_label(&raw mut (*def).pain, model.pain.as_ref());
        export_label(&raw mut (*def).death, model.death.as_ref());
        export_label(&raw mut (*def).overkill, model.overkill.as_ref());
        (*def).no_armour = model.no_armour;
    }
}

pub(super) unsafe fn export_label(def: *mut label_offset_c, model: Option<&LabelOffset>) {
    unsafe {
        set_text(
            &raw mut (*def).label,
            model.map_or("", |label| &label.label),
        );
        (*def).offset = model.map_or(0, |label| label.offset);
    }
}

unsafe fn export_light(def: *mut dlight_info_c, model: &DynamicLight) {
    unsafe {
        (*def).r#type = model.kind as c_int;
        set_text(&raw mut (*def).shape, &model.shape);
        (*def).radius = model.radius;
        (*def).colour = rgb(model.colour);
        (*def).height = model.height;
        (*def).leaky = model.leaky;
    }
}
