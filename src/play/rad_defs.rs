//! RTS scripts, as C++ has them.
//!
//! The same as in `cpp/src/rad_defs.h`, where the comments are until no C++ code uses
//! them any more.  Made from the debug information of the C++ compiler.
//!
//! `src/script_export.rs` fills them.  They are constant during a game, except for the
//! caches in them.

#![allow(non_camel_case_types, non_upper_case_globals)]

use std::ffi::{c_char, c_int, c_void};

use crate::m_math::angle_t;
use crate::play::ddf::sfx_t;
use crate::play::ddf::thing::{benefit_t, condition_check_t, mobjtype_c};
use crate::play::layout;
use crate::play::r_defs::{position_c, sector_t};

/// A running script.
#[repr(C)]
pub struct rad_trigger_t {
    pub next: *mut rad_trigger_t,
    pub prev: *mut rad_trigger_t,
    pub tag_next: *mut rad_trigger_t,
    pub tag_prev: *mut rad_trigger_t,
    pub info: *mut rad_script_t,
    pub disabled: bool,
    pub activated: bool,
    pub acti_players: c_int,
    pub repeats_left: c_int,
    pub repeat_delay: c_int,
    pub state: *mut rts_state_t,
    pub wait_tics: c_int,
    pub tip_slot: c_int,
    pub menu_style_name: *const c_char,
    pub menu_result: c_int,
    pub sfx_origin: position_c,
    pub wud_tag: c_int,
    pub wud_count: c_int,
    pub last_con_message: *const c_char,
}

// `s_sound_kind_e`

pub const PSOUND_Normal: c_int = 0;
pub const PSOUND_BossMan: c_int = 1;

// `changetex_type_e`

pub const CHTEX_RightUpper: c_int = 0;
pub const CHTEX_RightMiddle: c_int = 1;
pub const CHTEX_RightLower: c_int = 2;
pub const CHTEX_LeftUpper: c_int = 3;
pub const CHTEX_LeftMiddle: c_int = 4;
pub const CHTEX_LeftLower: c_int = 5;
pub const CHTEX_Sky: c_int = 6;
pub const CHTEX_Floor: c_int = 7;
pub const CHTEX_Ceiling: c_int = 8;

pub const REPEAT_FOREVER: c_int = 0;

#[repr(C)]
pub struct s_tip_t {
    pub tip_text: *mut c_char,
    pub tip_ldf: *mut c_char,
    pub tip_graphic: *mut c_char,
    pub display_time: c_int,
    pub playsound: bool,
    pub gfx_scale: f32,
}

#[repr(C)]
pub struct s_tip_prop_t {
    pub slot_num: c_int,
    pub x_pos: f32,
    pub y_pos: f32,
    pub left_just: c_int,
    pub color_name: *mut c_char,
    pub translucency: f32,
    pub time: c_int,
}

#[repr(C)]
pub struct s_show_menu_t {
    pub use_ldf: bool,
    pub title: *mut c_char,
    pub options: [*mut c_char; 9],
}

#[repr(C)]
pub struct s_menu_style_t {
    pub style: *mut c_char,
}

#[repr(C)]
pub struct s_jump_on_t {
    pub labels: [*mut c_char; 9],
}

#[repr(C)]
pub struct s_thing_t {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub angle: angle_t,
    pub slope: f32,
    pub tag: c_int,
    pub appear: c_int,
    pub thing_name: *mut c_char,
    pub thing_type: c_int,
    pub ambush: bool,
    pub spawn_effect: bool,
}

#[repr(C)]
pub struct s_damagep_t {
    pub damage_amount: f32,
}

#[repr(C)]
pub struct s_healp_t {
    pub limit: f32,
    pub heal_amount: f32,
}

#[repr(C)]
pub struct s_armour_t {
    pub r#type: c_int,
    pub limit: f32,
    pub armour_amount: f32,
}

#[repr(C)]
pub struct s_benefit_t {
    pub benefit: *mut benefit_t,
    pub lose_it: bool,
}

#[repr(C)]
pub struct s_damage_monsters_t {
    pub thing_name: *mut c_char,
    pub thing_type: c_int,
    pub thing_tag: c_int,
    pub damage_amount: f32,
}

#[repr(C)]
pub struct s_skill_t {
    pub skill: c_int,
    pub respawn: bool,
    pub fastmonsters: bool,
}

#[repr(C)]
pub struct s_gotomap_t {
    pub map_name: *mut c_char,
    pub skip_all: bool,
    pub is_hub: bool,
    pub tag: c_int,
}

#[repr(C)]
pub struct s_sound_t {
    pub kind: c_int,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub sfx: *mut sfx_t,
}

#[repr(C)]
pub struct s_music_t {
    pub playnum: c_int,
    pub looping: bool,
}

#[repr(C)]
pub struct s_movesector_t {
    pub tag: c_int,
    pub secnum: c_int,
    pub is_ceiling: bool,
    pub relative: bool,
    pub value: f32,
}

#[repr(C)]
pub struct s_lightsector_t {
    pub tag: c_int,
    pub secnum: c_int,
    pub relative: bool,
    pub value: f32,
}

#[repr(C)]
pub struct s_enabler_t {
    pub script_name: *mut c_char,
    pub tag: c_int,
    pub new_disabled: bool,
}

#[repr(C)]
pub struct s_lineactivator_t {
    pub typenum: c_int,
    pub tag: c_int,
}

#[repr(C)]
pub struct s_lineunblocker_t {
    pub tag: c_int,
}

#[repr(C)]
pub struct s_jump_t {
    pub label: *mut c_char,
    pub cache_state: *mut rts_state_t,
    pub random_chance: f32,
}

#[repr(C)]
pub struct s_exit_t {
    pub exittime: c_int,
    pub is_secret: bool,
}

#[repr(C)]
pub struct s_changetex_t {
    pub what: c_int,
    pub texname: [c_char; 10],
    pub tag: c_int,
    pub subtag: c_int,
}

#[repr(C)]
pub struct s_thing_event_t {
    pub thing_name: *mut c_char,
    pub thing_type: c_int,
    pub thing_tag: c_int,
    pub label: *mut c_char,
    pub offset: c_int,
}

#[repr(C)]
pub struct rts_state_t {
    pub next: *mut rts_state_t,
    pub prev: *mut rts_state_t,
    pub tics: c_int,
    pub action: Option<unsafe extern "C" fn(*mut rad_trigger_t, *mut c_void)>,
    pub param: *mut c_void,
    pub label: *mut c_char,
}

#[repr(C)]
pub struct rts_path_t {
    pub next: *mut rts_path_t,
    pub name: *mut c_char,
    pub cached_scr: *mut rad_script_t,
}

#[repr(C)]
pub struct s_ondeath_t {
    pub next: *mut s_ondeath_t,
    pub thing_name: *mut c_char,
    pub thing_type: c_int,
    pub threshhold: c_int,
    pub cached_info: *const mobjtype_c,
}

#[repr(C)]
pub struct s_onheight_t {
    pub next: *mut s_onheight_t,
    pub is_ceil: bool,
    pub z1: f32,
    pub z2: f32,
    pub sec_num: c_int,
    pub cached_sector: *mut sector_t,
}

#[repr(C)]
pub struct s_wait_until_dead_t {
    pub tag: c_int,
    pub mon_names: [*mut c_char; 10],
}

#[repr(C)]
pub struct rad_script_t {
    pub next: *mut rad_script_t,
    pub prev: *mut rad_script_t,
    pub mapid: *mut c_char,
    pub appear: c_int,
    pub min_players: c_int,
    pub max_players: c_int,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rad_x: f32,
    pub rad_y: f32,
    pub rad_z: f32,
    pub script_name: *mut c_char,
    pub tag: c_int,
    pub absolute_req_players: c_int,
    pub tagged_disabled: bool,
    pub tagged_use: bool,
    pub tagged_independent: bool,
    pub tagged_immediate: bool,
    pub repeat_count: c_int,
    pub repeat_delay: c_int,
    pub boss_trig: *mut s_ondeath_t,
    pub height_trig: *mut s_onheight_t,
    pub cond_trig: *mut condition_check_t,
    pub next_in_path: *mut rts_path_t,
    pub next_path_total: c_int,
    pub path_event_label: *mut c_char,
    pub path_event_offset: c_int,
    pub first_state: *mut rts_state_t,
    pub last_state: *mut rts_state_t,
    pub crc: u32,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(s_tip_t: 40 {
    tip_text: 0,
    tip_ldf: 8,
    tip_graphic: 16,
    display_time: 24,
    playsound: 28,
    gfx_scale: 32,
});

layout!(s_tip_prop_t: 32 {
    slot_num: 0,
    x_pos: 4,
    y_pos: 8,
    left_just: 12,
    color_name: 16,
    translucency: 24,
    time: 28,
});

layout!(s_show_menu_t: 88 {
    use_ldf: 0,
    title: 8,
    options: 16,
});

layout!(s_menu_style_t: 8 {
    style: 0,
});

layout!(s_jump_on_t: 72 {
    labels: 0,
});

layout!(s_thing_t: 48 {
    x: 0,
    y: 4,
    z: 8,
    angle: 12,
    slope: 16,
    tag: 20,
    appear: 24,
    thing_name: 32,
    thing_type: 40,
    ambush: 44,
    spawn_effect: 45,
});

layout!(s_damagep_t: 4 {
    damage_amount: 0,
});

layout!(s_healp_t: 8 {
    limit: 0,
    heal_amount: 4,
});

layout!(s_armour_t: 12 {
    r#type: 0,
    limit: 4,
    armour_amount: 8,
});

layout!(s_benefit_t: 16 {
    benefit: 0,
    lose_it: 8,
});

layout!(s_damage_monsters_t: 24 {
    thing_name: 0,
    thing_type: 8,
    thing_tag: 12,
    damage_amount: 16,
});

layout!(s_skill_t: 8 {
    skill: 0,
    respawn: 4,
    fastmonsters: 5,
});

layout!(s_gotomap_t: 16 {
    map_name: 0,
    skip_all: 8,
    is_hub: 9,
    tag: 12,
});

layout!(s_sound_t: 24 {
    kind: 0,
    x: 4,
    y: 8,
    z: 12,
    sfx: 16,
});

layout!(s_music_t: 8 {
    playnum: 0,
    looping: 4,
});

layout!(s_movesector_t: 16 {
    tag: 0,
    secnum: 4,
    is_ceiling: 8,
    relative: 9,
    value: 12,
});

layout!(s_lightsector_t: 16 {
    tag: 0,
    secnum: 4,
    relative: 8,
    value: 12,
});

layout!(s_enabler_t: 16 {
    script_name: 0,
    tag: 8,
    new_disabled: 12,
});

layout!(s_lineactivator_t: 8 {
    typenum: 0,
    tag: 4,
});

layout!(s_lineunblocker_t: 4 {
    tag: 0,
});

layout!(s_jump_t: 24 {
    label: 0,
    cache_state: 8,
    random_chance: 16,
});

layout!(s_exit_t: 8 {
    exittime: 0,
    is_secret: 4,
});

layout!(s_changetex_t: 24 {
    what: 0,
    texname: 4,
    tag: 16,
    subtag: 20,
});

layout!(s_thing_event_t: 32 {
    thing_name: 0,
    thing_type: 8,
    thing_tag: 12,
    label: 16,
    offset: 24,
});

layout!(rts_state_t: 48 {
    next: 0,
    prev: 8,
    tics: 16,
    action: 24,
    param: 32,
    label: 40,
});

layout!(rts_path_t: 24 {
    next: 0,
    name: 8,
    cached_scr: 16,
});

layout!(s_ondeath_t: 32 {
    next: 0,
    thing_name: 8,
    thing_type: 16,
    threshhold: 20,
    cached_info: 24,
});

layout!(s_onheight_t: 32 {
    next: 0,
    is_ceil: 8,
    z1: 12,
    z2: 16,
    sec_num: 20,
    cached_sector: 24,
});

layout!(s_wait_until_dead_t: 88 {
    tag: 0,
    mon_names: 8,
});

layout!(rad_script_t: 176 {
    next: 0,
    prev: 8,
    mapid: 16,
    appear: 24,
    min_players: 28,
    max_players: 32,
    x: 36,
    y: 40,
    z: 44,
    rad_x: 48,
    rad_y: 52,
    rad_z: 56,
    script_name: 64,
    tag: 72,
    absolute_req_players: 76,
    tagged_disabled: 80,
    tagged_use: 81,
    tagged_independent: 82,
    tagged_immediate: 83,
    repeat_count: 84,
    repeat_delay: 88,
    boss_trig: 96,
    height_trig: 104,
    cond_trig: 112,
    next_in_path: 120,
    next_path_total: 128,
    path_event_label: 136,
    path_event_offset: 144,
    first_state: 152,
    last_state: 160,
    crc: 168,
});

layout!(rad_trigger_t: 112 {
    next: 0,
    prev: 8,
    tag_next: 16,
    tag_prev: 24,
    info: 32,
    disabled: 40,
    activated: 41,
    acti_players: 44,
    repeats_left: 48,
    repeat_delay: 52,
    state: 56,
    wait_tics: 64,
    tip_slot: 68,
    menu_style_name: 72,
    menu_result: 80,
    sfx_origin: 84,
    wud_tag: 96,
    wud_count: 100,
    last_con_message: 104,
});
