//! Weapon definitions.
//!
//! The same as in `cpp/ddf/weapon.h`, where the comments are until no C++ code uses them any
//! more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types, non_upper_case_globals)]

use std::ffi::c_int;

use crate::m_math::angle_t;
use crate::play::ddf::attack::atkdef_c;
use crate::play::ddf::{sfx_t, strent_c, vector_t};
use crate::play::layout;

// `weapon_flag_e`

pub const WPSP_None: c_int = 0x0;
pub const WPSP_SilentToMon: c_int = 0x1;
pub const WPSP_Animated: c_int = 0x2;
pub const WPSP_SwitchAway: c_int = 0x10;
pub const WPSP_Trigger: c_int = 0x100;
pub const WPSP_Fresh: c_int = 0x200;
pub const WPSP_Manual: c_int = 0x400;
pub const WPSP_Partial: c_int = 0x800;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weapondef_c {
    pub name: strent_c,
    pub attack: [*mut atkdef_c; 2],
    pub ammo: [c_int; 2],
    pub ammopershot: [c_int; 2],
    pub clip_size: [c_int; 2],
    pub autofire: [bool; 2],
    pub kick: f32,
    pub state_grp: vector_t,
    pub up_state: c_int,
    pub down_state: c_int,
    pub ready_state: c_int,
    pub empty_state: c_int,
    pub idle_state: c_int,
    pub attack_state: [c_int; 2],
    pub reload_state: [c_int; 2],
    pub discard_state: [c_int; 2],
    pub warmup_state: [c_int; 2],
    pub flash_state: [c_int; 2],
    pub crosshair: c_int,
    pub zoom_state: c_int,
    pub no_cheat: bool,
    pub autogive: bool,
    pub feedback: bool,
    pub upgrade_weap: *mut weapondef_c,
    pub priority: c_int,
    pub dangerous: bool,
    pub eject_attack: *mut atkdef_c,
    pub idle: *mut sfx_t,
    pub engaged: *mut sfx_t,
    pub hit: *mut sfx_t,
    pub start: *mut sfx_t,
    pub sound1: *mut sfx_t,
    pub sound2: *mut sfx_t,
    pub sound3: *mut sfx_t,
    pub nothrust: bool,
    pub bind_key: c_int,
    pub specials: [c_int; 2],
    pub zoom_fov: angle_t,
    pub refire_inacc: bool,
    pub show_clip: bool,
    pub shared_clip: bool,
    pub bobbing: f32,
    pub swaying: f32,
    pub idle_wait: c_int,
    pub idle_chance: f32,
    pub model_skin: c_int,
    pub model_aspect: f32,
    pub model_bias: f32,
    pub model_forward: f32,
    pub model_side: f32,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(weapondef_c: 296 {
    name: 0,
    attack: 8,
    ammo: 24,
    ammopershot: 32,
    clip_size: 40,
    autofire: 48,
    kick: 52,
    state_grp: 56,
    up_state: 80,
    down_state: 84,
    ready_state: 88,
    empty_state: 92,
    idle_state: 96,
    attack_state: 100,
    reload_state: 108,
    discard_state: 116,
    warmup_state: 124,
    flash_state: 132,
    crosshair: 140,
    zoom_state: 144,
    no_cheat: 148,
    autogive: 149,
    feedback: 150,
    upgrade_weap: 152,
    priority: 160,
    dangerous: 164,
    eject_attack: 168,
    idle: 176,
    engaged: 184,
    hit: 192,
    start: 200,
    sound1: 208,
    sound2: 216,
    sound3: 224,
    nothrust: 232,
    bind_key: 236,
    specials: 240,
    zoom_fov: 248,
    refire_inacc: 252,
    show_clip: 253,
    shared_clip: 254,
    bobbing: 256,
    swaying: 260,
    idle_wait: 264,
    idle_chance: 268,
    model_skin: 272,
    model_aspect: 276,
    model_bias: 280,
    model_forward: 284,
    model_side: 288,
});
