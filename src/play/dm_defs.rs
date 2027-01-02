//! Structures of `cpp/src/dm_defs.h`.
//!
//! The enums of this header are in `constants.rs`.

#![allow(non_camel_case_types, non_snake_case)]

use std::ffi::c_int;

use crate::play::layout;

/// The options of a level.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct gameflags_t {
    /// checkparm of -nomonsters
    pub nomonsters: bool,

    /// checkparm of -fast
    pub fastparm: bool,

    pub respawn: bool,
    pub res_respawn: bool,
    pub itemrespawn: bool,

    pub true3dgameplay: bool,
    pub menu_grav: c_int,
    pub more_blood: bool,

    pub jump: bool,
    pub crouch: bool,
    pub mlook: bool,
    pub autoaim: c_int,

    pub cheats: bool,
    pub have_extra: bool,
    pub limit_zoom: bool,
    pub shadows: bool,
    pub halos: bool,

    pub edge_compat: bool,
    pub kicking: bool,
    pub weapon_switch: bool,
    pub pass_missile: bool,
    pub team_damage: bool,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout.cc.
layout!(gameflags_t: 32 {
    nomonsters: 0,
    fastparm: 1,
    respawn: 2,
    res_respawn: 3,
    itemrespawn: 4,
    true3dgameplay: 5,
    menu_grav: 8,
    more_blood: 12,
    jump: 13,
    crouch: 14,
    mlook: 15,
    autoaim: 16,
    cheats: 20,
    have_extra: 21,
    limit_zoom: 22,
    shadows: 23,
    halos: 24,
    edge_compat: 25,
    kicking: 26,
    weapon_switch: 27,
    pass_missile: 28,
    team_damage: 29,
});
