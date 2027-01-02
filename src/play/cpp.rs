//! Functions and variables which are still in C++.
//!
//! Made from the debug information of the C++ compiler.  Each one goes away when
//! its C++ file is translated.

#![allow(non_snake_case, non_upper_case_globals)]

use std::ffi::{c_char, c_int, c_void};

use crate::play::ddf::line::{linetype_c, sectortype_c};
use crate::play::ddf::sfx_t;
use crate::play::ddf::states::state_t;
use crate::play::ddf::thing::{condition_check_t, mobjtype_c};
use crate::play::ddf::weapon::weapondef_c;
use crate::play::dm_defs::gameflags_t;
use crate::play::e_player::{player_t, ticcmd_t};
use crate::play::ddf::colormap::colourmap_c;
use crate::play::opaque::{abstract_shader_c, image_c};
use crate::play::p_mobj::{iteminque_t, mobj_t, spawnpoint_t};
use crate::play::p_switch::switchdef_c;
use crate::play::r_defs::position_c;
use crate::play::rad_defs::rad_trigger_t;

#[rustfmt::skip]
unsafe extern "C" {
    pub static mut automapactive: bool;
    pub static mut consoleplayer: c_int;
    pub static mut deathmatch: c_int;
    pub static mut displayplayer: c_int;
    pub static mut donut: [linetype_c; 2];
    pub static mut exittime: c_int;
    pub static mut gameaction: c_int;
    pub static mut gameskill: c_int;
    pub static mut gamestate: c_int;
    pub static mut gametic: c_int;
    pub static mut level_flags: gameflags_t;
    pub static mut menuactive: bool;
    pub static mut netgame: bool;
    pub static mut numbots: c_int;
    pub static mut numplayers: c_int;
    pub static mut paused: bool;
    pub static mut players: [*mut player_t; 16];
    pub static mut precache: bool;
    pub static mut rts_menuactive: bool;
    pub static mut skyflatimage: *const image_c;
    pub static mut sky_image: *const image_c;
    pub static mut states: *mut state_t;
    pub static mut strict_errors: bool;
    pub static mut telept_effect: c_int;
    pub static mut telept_flash: c_int;

    pub unsafe fn AM_InitLevel();
    pub unsafe fn AM_Stop();
    pub unsafe fn CON_PlayerMessage(plyr: c_int, message: *const c_char, ...);
    pub unsafe fn CON_PlayerMessageLDF(plyr: c_int, message: *const c_char, ...);
    pub unsafe fn DDF_BoomClearGenTypes();
    pub unsafe fn DDF_BoomGetGenLine(number: c_int) -> *mut linetype_c;
    pub unsafe fn DDF_BoomGetGenSector(number: c_int) -> *mut sectortype_c;
    pub unsafe fn DDF_IsBoomLineType(num: c_int) -> bool;
    pub unsafe fn DDF_IsBoomSectorType(num: c_int) -> bool;
    pub unsafe fn DDF_WeaponIsUpgrade(weap: *mut weapondef_c, old: *mut weapondef_c) -> bool;
    pub unsafe fn E_BuildTiccmd(a0: *mut ticcmd_t);
    pub unsafe fn E_ClearInput();
    pub unsafe fn E_ProgressMessage(message: *const c_char);
    pub unsafe fn G_AddCoopStart(point: *const spawnpoint_t);
    pub unsafe fn G_AddDeathmatchStart(point: *const spawnpoint_t);
    pub unsafe fn G_AddHubStart(point: *const spawnpoint_t);
    pub unsafe fn G_AddVoodooDoll(point: *const spawnpoint_t);
    pub unsafe fn G_CheckConditions(mo: *mut mobj_t, cond: *mut condition_check_t) -> bool;
    pub unsafe fn G_CheckWhenAppear(appear: c_int) -> bool;
    pub unsafe fn G_ClearBodyQueue();
    pub unsafe fn G_ClearPlayerStarts();
    pub unsafe fn G_ExitLevel(this: c_int);
    pub unsafe fn G_ExitToLevel(name: *mut c_char, time: c_int, skip_all: bool);
    pub unsafe fn G_FindCoopPlayer(pnum: c_int) -> *mut spawnpoint_t;
    pub unsafe fn G_SecretExitLevel(this: c_int);
    pub unsafe fn M_WarnError(error: *const c_char, ...);
    pub unsafe fn MakeDLightShader(mo: *mut mobj_t) -> *mut abstract_shader_c;
    pub unsafe fn MakePlaneGlow(mo: *mut mobj_t) -> *mut abstract_shader_c;
    pub unsafe fn RAD_ResetTips();
    pub unsafe fn RGL_UpdateSkyBoxTextures() -> c_int;
    pub unsafe fn R_ComputeSkyHeights();
    pub unsafe fn R_StartFading(start: c_int, range: c_int);
    pub unsafe fn S_ChangeChannelNum();
    pub unsafe fn S_ChangeMusic(entrynum: c_int, r#loop: bool);
    pub unsafe fn S_StartFX(sfx: *mut sfx_t, category: c_int, pos: *mut position_c, flags: c_int);
    pub unsafe fn S_StopFX(pos: *mut position_c);
    pub unsafe fn S_StopLevelFX();
    pub unsafe fn W_ImageLookup(name: *const c_char, r#type: c_int, flags: c_int) -> *const image_c;
    pub unsafe fn W_PrecacheLevel();
    pub unsafe fn bridge_add_total_item();
    pub unsafe fn bridge_add_total_kill();
    pub unsafe fn bridge_add_total_secret();
    pub unsafe fn bridge_aggression() -> c_int;
    pub unsafe fn bridge_colourmap(name: *const c_char) -> *const colourmap_c;
    pub unsafe fn bridge_currmap_autotag() -> c_int;
    pub unsafe fn bridge_currmap_lump() -> *const c_char;
    pub unsafe fn bridge_currmap_music() -> c_int;
    pub unsafe fn bridge_delete_iteminque(item: *mut iteminque_t);
    pub unsafe fn bridge_delete_mobj(mo: *mut mobj_t);
    pub unsafe fn bridge_delete_player(p: *mut player_t);
    pub unsafe fn bridge_delete_trigger(trig: *mut rad_trigger_t);
    pub unsafe fn bridge_exit_to_hub(map_number: c_int, tag: c_int);
    pub unsafe fn bridge_exit_to_hub_name(map_name: *const c_char, tag: c_int);
    pub unsafe fn bridge_goobers() -> c_int;
    pub unsafe fn bridge_image_height(image: *const image_c) -> f32;
    pub unsafe fn bridge_language(name: *const c_char) -> *const c_char;
    pub unsafe fn bridge_language_is_valid(name: *const c_char) -> bool;
    pub unsafe fn bridge_linetype(number: c_int) -> *mut linetype_c;
    pub unsafe fn bridge_mobj_strref(r#ref: *mut c_void) -> *const mobjtype_c;
    pub unsafe fn bridge_mobjtype(name: *const c_char) -> *const mobjtype_c;
    pub unsafe fn bridge_mobjtype_by_number(number: c_int) -> *const mobjtype_c;
    pub unsafe fn bridge_new_iteminque() -> *mut iteminque_t;
    pub unsafe fn bridge_new_mobj() -> *mut mobj_t;
    pub unsafe fn bridge_new_player() -> *mut player_t;
    pub unsafe fn bridge_new_trigger() -> *mut rad_trigger_t;
    pub unsafe fn bridge_sectortype(number: c_int) -> *mut sectortype_c;
    pub unsafe fn bridge_setup_donut();
    pub unsafe fn bridge_sfx(name: *const c_char) -> *mut sfx_t;
    pub unsafe fn bridge_sfx_looping(index: c_int) -> bool;
    pub unsafe fn bridge_stomp_forced_off() -> bool;
    pub unsafe fn bridge_switch(index: c_int) -> *mut switchdef_c;
    pub unsafe fn bridge_switch_count() -> c_int;
    pub unsafe fn bridge_thing_find_label(info: *const mobjtype_c, label: *const c_char) -> c_int;
    pub unsafe fn bridge_thing_state(info: *const mobjtype_c, stnum: c_int) -> c_int;
    pub unsafe fn bridge_weapon_sprites_exist(info: *mut weapondef_c) -> bool;
    pub unsafe fn bridge_weapon_state(info: *mut weapondef_c, stnum: c_int) -> c_int;
    pub unsafe fn bridge_weapondef(index: c_int) -> *mut weapondef_c;
    pub unsafe fn bridge_weapondef_count() -> c_int;
    pub unsafe fn bridge_zoom_fov() -> c_int;
}
