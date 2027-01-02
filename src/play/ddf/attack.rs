//! Attack definitions.
//!
//! The same as in `cpp/ddf/attack.h`, where the comments are until no C++ code uses them any
//! more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types, non_upper_case_globals)]

use std::ffi::c_int;

use crate::m_math::angle_t;
use crate::play::ddf::thing::{damage_c, mobjtype_c};
use crate::play::ddf::{sfx_t, strent_c};
use crate::play::layout;

// `attackstyle_e`

pub const ATK_NONE: c_int = 0;
pub const ATK_PROJECTILE: c_int = 1;
pub const ATK_SPAWNER: c_int = 2;
pub const ATK_TRIPLESPAWNER: c_int = 3;
pub const ATK_SPREADER: c_int = 4;
pub const ATK_RANDOMSPREAD: c_int = 5;
pub const ATK_SHOT: c_int = 6;
pub const ATK_TRACKER: c_int = 7;
pub const ATK_CLOSECOMBAT: c_int = 8;
pub const ATK_SHOOTTOSPOT: c_int = 9;
pub const ATK_SKULLFLY: c_int = 10;
pub const ATK_SMARTPROJECTILE: c_int = 11;
pub const ATK_SPRAY: c_int = 12;
pub const NUMATKCLASS: c_int = 13;

// `attackflags_e`

pub const AF_None: c_int = 0x0;
pub const AF_TraceSmoke: c_int = 0x1;
pub const AF_KillFailedSpawn: c_int = 0x2;
pub const AF_PrestepSpawn: c_int = 0x4;
pub const AF_SpawnTelefrags: c_int = 0x8;
pub const AF_NeedSight: c_int = 0x10;
pub const AF_FaceTarget: c_int = 0x20;
pub const AF_Player: c_int = 0x40;
pub const AF_ForceAim: c_int = 0x80;
pub const AF_AngledSpawn: c_int = 0x100;
pub const AF_NoTriggerLines: c_int = 0x200;
pub const AF_SilentToMon: c_int = 0x400;
pub const AF_NoTarget: c_int = 0x800;
pub const AF_Vampire: c_int = 0x1000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct atkdef_c {
    pub name: strent_c,
    pub attackstyle: c_int,
    pub flags: c_int,
    pub initsound: *mut sfx_t,
    pub sound: *mut sfx_t,
    pub accuracy_slope: f32,
    pub accuracy_angle: angle_t,
    pub xoffset: f32,
    pub yoffset: f32,
    pub angle_offset: angle_t,
    pub slope_offset: f32,
    pub trace_angle: angle_t,
    pub assault_speed: f32,
    pub height: f32,
    pub range: f32,
    pub count: c_int,
    pub tooclose: c_int,
    pub berserk_mul: f32,
    pub damage: damage_c,
    pub attack_class: c_int,
    pub objinitstate: c_int,
    pub objinitstate_ref: strent_c,
    pub notracechance: f32,
    pub keepfirechance: f32,
    pub atk_mobj: *const mobjtype_c,
    pub spawnedobj: *const mobjtype_c,
    pub spawnedobj_ref: strent_c,
    pub spawn_limit: c_int,
    pub puff: *const mobjtype_c,
    pub puff_ref: strent_c,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(atkdef_c: 240 {
    name: 0,
    attackstyle: 8,
    flags: 12,
    initsound: 16,
    sound: 24,
    accuracy_slope: 32,
    accuracy_angle: 36,
    xoffset: 40,
    yoffset: 44,
    angle_offset: 48,
    slope_offset: 52,
    trace_angle: 56,
    assault_speed: 60,
    height: 64,
    range: 68,
    count: 72,
    tooclose: 76,
    berserk_mul: 80,
    damage: 88,
    attack_class: 168,
    objinitstate: 172,
    objinitstate_ref: 176,
    notracechance: 184,
    keepfirechance: 188,
    atk_mobj: 192,
    spawnedobj: 200,
    spawnedobj_ref: 208,
    spawn_limit: 216,
    puff: 224,
    puff_ref: 232,
});
