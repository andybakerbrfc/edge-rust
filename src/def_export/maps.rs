//! Episodes, levels, and the types of lines and sectors.

use std::ffi::c_int;
use std::ptr::null;

use edge_core::domain::{Finale, HeightReference, MovingPlane, SectorLight, TriggerEffect};

use super::things::export_damage;
use super::{
    Exporter, bridge_add_game_anim, bridge_add_game_frame, bridge_add_map_position,
    bridge_add_text, bridge_new_level, bridge_new_linetype, bridge_new_sectortype, c_text, lump,
    rgb, set_text, sound, thing,
};
use crate::play::constants::FLO_UNUSED;
use crate::play::ddf::level::map_finaledef_c;
use crate::play::ddf::line::{
    EFCTL_None, EFCTL_Remove, REF_CEILING, REF_HIGHEST, REF_INCLUDE, REF_NEXT, lightdef_c,
    movplanedef_c,
};

impl Exporter<'_> {
    pub(super) unsafe fn export_games(&self) {
        for (model, &def) in self.definitions.games.iter().zip(&self.games) {
            unsafe {
                set_text(&raw mut (*def).name, &model.name);
                for animation in &model.animations {
                    let level = animation.level.as_ref().map(|level| c_text(level));
                    let level = level.as_ref().map_or(null(), |level| level.as_ptr());
                    let anim = bridge_add_game_anim(def, level);
                    for frame in &animation.frames {
                        let pic = c_text(&frame.graphic);
                        bridge_add_game_frame(anim, pic.as_ptr(), frame.tics, frame.x, frame.y);
                    }
                }
                for position in &model.map_positions {
                    let name = c_text(&position.name);
                    bridge_add_map_position(def, name.as_ptr(), position.x, position.y);
                }
                (*def).background = lump(&model.background);
                (*def).splatpic = lump(&model.splat_graphic);
                (*def).yah = [lump(&model.you_are_here[0]), lump(&model.you_are_here[1])];
                set_text(&raw mut (*def).bg_camera, &model.background_camera);
                (*def).music = model.music;
                (*def).percent = sound(model.percent_sound.as_ref());
                (*def).done = sound(model.done_sound.as_ref());
                (*def).endmap = sound(model.end_map_sound.as_ref());
                (*def).nextmap = sound(model.next_map_sound.as_ref());
                (*def).accel_snd = sound(model.accel_sound.as_ref());
                (*def).frag_snd = sound(model.frag_sound.as_ref());
                (*def).firstmap = lump(&model.first_map);
                (*def).namegraphic = lump(&model.name_graphic);
                for pic in &model.title_graphics {
                    bridge_add_text(&raw mut (*def).titlepics, c_text(pic).as_ptr());
                }
                (*def).titlemusic = model.title_music;
                (*def).titletics = model.title_time;
                (*def).special_music = model.special_music;
                (*def).lighting = model.lighting as c_int;
            }
        }
    }

    pub(super) unsafe fn export_levels(&self) {
        for model in &self.definitions.levels {
            let def = bridge_new_level();
            unsafe {
                set_text(&raw mut (*def).name, &model.name);
                set_text(&raw mut (*def).description, &model.description);
                (*def).namegraphic = lump(&model.name_graphic);
                (*def).lump = lump(&model.lump_name);
                (*def).sky = lump(&model.sky);
                (*def).surround = lump(&model.surround);
                (*def).music = model.music;
                (*def).partime = model.par_time;
                // lookup episodes
                (*def).episode = self.game(model.episode.as_ref());
                let episode = model.episode.as_deref().unwrap_or_default();
                set_text(&raw mut (*def).episode_name, episode);
                (*def).force_on = model.force_on.bits() as c_int;
                (*def).force_off = model.force_off.bits() as c_int;
                (*def).nextmapname = lump(&model.next_map);
                (*def).secretmapname = lump(&model.secret_map);
                (*def).autotag = model.auto_tag;
                (*def).wistyle = model.intermission as c_int;
                self.export_finale(&raw mut (*def).f_pre, &model.pre);
                self.export_finale(&raw mut (*def).f_end, &model.end);
            }
        }
    }

    unsafe fn export_finale(&self, def: *mut map_finaledef_c, model: &Finale) {
        unsafe {
            set_text(&raw mut (*def).text, &model.text);
            (*def).text_back = lump(&model.text_graphic);
            (*def).text_flat = lump(&model.text_flat);
            (*def).text_speed = model.text_speed;
            (*def).text_wait = model.text_wait as u32;
            (*def).text_colmap = self.colourmap(model.text_colourmap.as_ref());
            for pic in &model.graphics {
                bridge_add_text(&raw mut (*def).pics, c_text(pic).as_ptr());
            }
            (*def).picwait = model.graphic_wait as u32;
            (*def).docast = model.has_cast;
            (*def).dobunny = model.has_bunny;
            (*def).music = model.music;
        }
    }

    pub(super) unsafe fn export_lines(&self) {
        for model in &self.definitions.lines {
            let def = bridge_new_linetype();
            unsafe {
                (*def).number = model.number;
                (*def).newtrignum = model.new_trigger;
                (*def).r#type = model.trigger as c_int;
                (*def).obj = model.activators.bits() as c_int;
                (*def).keys = model.keys.bits() as c_int;
                (*def).count = model.count;
                export_plane(&raw mut (*def).f, &model.floor);
                export_plane(&raw mut (*def).c, &model.ceiling);

                (*def).d.dodonut = model.donut.is_donut;
                (*def).d.d_sfxin = sound(model.donut.in_sound.as_ref());
                (*def).d.d_sfxinstop = sound(model.donut.in_stop_sound.as_ref());
                (*def).d.d_sfxout = sound(model.donut.out_sound.as_ref());
                (*def).d.d_sfxoutstop = sound(model.donut.out_stop_sound.as_ref());

                (*def).s.r#type = model.slider.kind as c_int;
                (*def).s.speed = model.slider.speed;
                (*def).s.wait = model.slider.pause_time;
                (*def).s.see_through = model.slider.see_through;
                (*def).s.distance = model.slider.distance;
                (*def).s.sfx_start = sound(model.slider.start_sound.as_ref());
                (*def).s.sfx_open = sound(model.slider.open_sound.as_ref());
                (*def).s.sfx_close = sound(model.slider.close_sound.as_ref());
                (*def).s.sfx_stop = sound(model.slider.stop_sound.as_ref());

                (*def).ladder.height = model.ladder_height;

                let teleport = &raw mut (*def).t;
                (*teleport).teleport = model.teleport.is_teleport;
                (*teleport).inspawnobj = thing(&model.teleport.in_effect);
                set_text(
                    &raw mut (*teleport).inspawnobj_ref,
                    &model.teleport.in_effect,
                );
                (*teleport).outspawnobj = thing(&model.teleport.out_effect);
                set_text(
                    &raw mut (*teleport).outspawnobj_ref,
                    &model.teleport.out_effect,
                );
                (*teleport).delay = model.teleport.delay;
                (*teleport).special = model.teleport.special.bits() as c_int;

                (*def).l = light(&model.light);
                (*def).e_exit = model.exit as c_int;
                (*def).hub_exit = model.hub_exit;
                (*def).s_xspeed = model.scroll_x_speed;
                (*def).s_yspeed = model.scroll_y_speed;
                (*def).scroll_parts = model.scroll_parts.bits() as c_int;
                set_text(&raw mut (*def).failedmessage, &model.failed_message);
                (*def).failed_sfx = sound(model.failed_sound.as_ref());
                (*def).use_colourmap = self.colourmap(model.colourmap.as_ref());
                (*def).gravity = model.gravity.unwrap_or(FLO_UNUSED);
                (*def).friction = model.friction.unwrap_or(FLO_UNUSED);
                (*def).viscosity = model.viscosity.unwrap_or(FLO_UNUSED);
                (*def).drag = model.drag.unwrap_or(FLO_UNUSED);
                (*def).ambient_sfx = sound(model.ambient_sound.as_ref());
                (*def).activate_sfx = sound(model.activate_sound.as_ref());
                (*def).music = model.music;
                (*def).autoline = model.automatic;
                (*def).singlesided = model.single_sided;
                (*def).ef.r#type = model.extra_floor.kind.bits() as c_int;
                let removes = model.extra_floor.removes;
                (*def).ef.control = if removes { EFCTL_Remove } else { EFCTL_None };
                (*def).translucency = model.translucency;
                (*def).appear = model.when_appear.bits() as c_int;
                (*def).special_flags = model.special.bits() as c_int;
                (*def).trigger_effect = match model.trigger_effect {
                    TriggerEffect::None => 0,
                    TriggerEffect::Enable => 1,
                    TriggerEffect::Disable => -1,
                };
                (*def).line_effect = model.line_effect.bits() as c_int;
                (*def).line_parts = model.line_parts.bits() as c_int;
                (*def).sector_effect = model.sector_effect.bits() as c_int;
                (*def).portal_effect = model.portal_effect.bits() as c_int;
                (*def).slope_type = model.slope_type.bits() as c_int;
                (*def).fx_color = rgb(model.effect_colour);
            }
        }
    }

    pub(super) unsafe fn export_sectors(&self) {
        for model in &self.definitions.sectors {
            let def = bridge_new_sectortype();
            unsafe {
                (*def).number = model.number;
                (*def).secret = model.secret;
                (*def).hub = model.hub;
                (*def).gravity = model.gravity;
                (*def).friction = model.friction;
                (*def).viscosity = model.viscosity;
                (*def).drag = model.drag;
                export_plane(&raw mut (*def).f, &model.floor);
                export_plane(&raw mut (*def).c, &model.ceiling);
                (*def).l = light(&model.light);
                export_damage(&raw mut (*def).damage, &model.damage);
                (*def).special_flags = model.special.bits() as c_int;
                (*def).e_exit = model.exit as c_int;
                (*def).use_colourmap = self.colourmap(model.colourmap.as_ref());
                (*def).ambient_sfx = sound(model.ambient_sound.as_ref());
                (*def).splash_sfx = sound(model.splash_sound.as_ref());
                (*def).appear = model.when_appear.bits() as c_int;
                (*def).push_speed = model.push_speed;
                (*def).push_zspeed = model.push_z_speed;
                (*def).push_angle = model.push_angle.0;
            }
        }
    }
}

unsafe fn export_plane(def: *mut movplanedef_c, model: &MovingPlane) {
    unsafe {
        (*def).r#type = model.kind as c_int;
        (*def).is_ceiling = model.is_ceiling;
        (*def).speed_up = model.speed_up;
        (*def).speed_down = model.speed_down;
        (*def).destref = height_reference(&model.destination_reference);
        (*def).dest = model.destination;
        (*def).otherref = height_reference(&model.other_reference);
        (*def).other = model.other;
        (*def).tex = lump(&model.texture);
        (*def).crush_damage = model.crush_damage;
        (*def).wait = model.pause_time;
        (*def).prewait = model.wait_time;
        (*def).sfxstart = sound(model.start_sound.as_ref());
        (*def).sfxup = sound(model.up_sound.as_ref());
        (*def).sfxdown = sound(model.down_sound.as_ref());
        (*def).sfxstop = sound(model.stop_sound.as_ref());
        (*def).scroll_angle = model.scroll_angle.0;
        (*def).scroll_speed = model.scroll_speed;
        (*def).ignore_texture = model.ignore_texture;
    }
}

fn height_reference(model: &HeightReference) -> c_int {
    let modifiers = [
        (model.ceiling, REF_CEILING),
        (model.highest, REF_HIGHEST),
        (model.next, REF_NEXT),
        (model.include, REF_INCLUDE),
    ];
    let set = modifiers.iter().filter(|(on, _)| *on).map(|(_, bit)| bit);
    model.base as c_int | set.sum::<c_int>()
}

fn light(model: &SectorLight) -> lightdef_c {
    lightdef_c {
        r#type: model.kind as c_int,
        level: model.level,
        chance: model.chance,
        darktime: model.dark_time,
        brighttime: model.bright_time,
        sync: model.sync,
        step: model.step,
    }
}
