//! Player state structure.
//!
//! The same structures as in `cpp/src/e_player.h`, `cpp/src/p_weapon.h` and
//! `cpp/src/e_ticcmd.h`, where their comments are until no C++ code uses them any
//! more.

#![allow(non_camel_case_types)]

use std::ffi::{c_char, c_int, c_void};

use crate::play::ddf::states::state_t;
use crate::play::ddf::thing::mobjtype_c;
use crate::play::ddf::weapon::weapondef_c;
use crate::play::layout;
use crate::play::ddf::colormap::colourmap_c;
use crate::play::opaque::net_node_c;
use crate::play::p_mobj::mobj_t;

/// Networking and tick handling related.
pub const BACKUPTICS: usize = 12;
pub const MAX_PLAYNAME: usize = 32;
/// The maximum number of players, multiplayer/networking.
pub const MAXPLAYERS: usize = 16;
/// maximum weapons player can hold at once
pub const MAXWEAPONS: usize = 64;
pub const NUMAMMO: usize = 16;
pub const NUMARMOUR: usize = 5;
pub const NUMPOWERS: usize = 16;
/// -AJA- Savegame code relies on NUMPSPRITES == 4.
pub const NUMPSPRITES: usize = 4;

/// Initialises the commands of a player.
pub type cmd_builder = unsafe extern "C" fn(*const player_t, *mut c_void, *mut ticcmd_t);

/// The data sampled per tick (single player)
/// and transmitted to other peers (multiplayer).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ticcmd_t {
    pub angleturn: i16,
    pub mlookturn: i16,
    pub consistency: u16,
    pub player_idx: i16,
    pub forwardmove: i8,
    pub sidemove: i8,
    pub upwardmove: i8,
    pub buttons: u8,
    pub extbuttons: u8,
    pub chatchar: u8,
    pub unused2: u8,
    pub unused3: u8,
}

/// The amount of ammo available, and the maximum.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct playerammo_t {
    pub num: c_int,
    pub max: c_int,
}

/// Per-player Weapon Info.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct playerweapon_t {
    pub info: *mut weapondef_c,
    pub owned: bool,
    pub flags: c_int,
    pub clip_size: [c_int; 2],
    pub model_skin: c_int,
}

/// Overlay psprites are scaled shapes drawn directly on the view screen.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct pspdef_t {
    pub state: *const state_t,
    pub next_state: *const state_t,
    pub tics: c_int,
    pub sx: f32,
    pub sy: f32,
    pub visibility: f32,
    pub vis_target: f32,
}

/// Extended player object info.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct player_t {
    pub pnum: c_int,
    pub cmd: ticcmd_t,
    pub playerstate: c_int,
    pub playerflags: c_int,
    pub mo: *mut mobj_t,
    pub playername: [c_char; MAX_PLAYNAME],
    pub actual_speed: f32,
    pub viewz: f32,
    pub viewheight: f32,
    pub deltaviewheight: f32,
    pub std_viewheight: f32,
    pub bob: f32,
    pub kick_offset: f32,
    pub zoom_fov: c_int,
    pub health: f32,
    pub armours: [f32; NUMARMOUR],
    pub armour_types: [*const mobjtype_c; NUMARMOUR],
    pub totalarmour: f32,
    pub powers: [f32; NUMPOWERS],
    pub keep_powers: c_int,
    pub cards: c_int,
    pub ready_wp: c_int,
    pub pending_wp: c_int,
    pub weapons: [playerweapon_t; MAXWEAPONS],
    pub key_choices: [c_int; 10],
    pub avail_weapons: [c_int; 10],
    pub ammo: [playerammo_t; NUMAMMO],
    pub attackdown: [bool; 2],
    pub usedown: bool,
    pub actiondown: [bool; 2],
    pub cheats: c_int,
    pub refire: c_int,
    pub frags: c_int,
    pub totalfrags: c_int,
    pub killcount: c_int,
    pub itemcount: c_int,
    pub secretcount: c_int,
    pub leveltime: c_int,
    pub damagecount: c_int,
    pub bonuscount: c_int,
    pub attacker: *mut mobj_t,
    pub damage_pain: f32,
    pub extralight: c_int,
    pub flash: bool,
    pub effect_colourmap: *const colourmap_c,
    pub effect_left: c_int,
    pub psprites: [pspdef_t; NUMPSPRITES],
    pub action_psp: c_int,
    pub jumpwait: c_int,
    pub idlewait: c_int,
    pub splashwait: c_int,
    pub air_in_lungs: c_int,
    pub underwater: bool,
    pub swimming: bool,
    pub wet_feet: bool,
    pub grin_count: c_int,
    pub attackdown_count: c_int,
    pub face_index: c_int,
    pub face_count: c_int,
    pub remember_atk: [c_int; 2],
    pub weapon_last_frame: c_int,
    pub consistency: [i16; BACKUPTICS],
    pub in_cmds: [ticcmd_t; BACKUPTICS],
    pub out_cmds: [ticcmd_t; BACKUPTICS],
    pub in_tic: c_int,
    pub node: *mut net_node_c,
    pub builder: Option<cmd_builder>,
    pub build_data: *mut c_void,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout.cc.
layout!(ticcmd_t: 16 {
    angleturn: 0,
    mlookturn: 2,
    consistency: 4,
    player_idx: 6,
    forwardmove: 8,
    sidemove: 9,
    upwardmove: 10,
    buttons: 11,
    extbuttons: 12,
    chatchar: 13,
    unused2: 14,
    unused3: 15,
});
layout!(playerammo_t: 8 {
    num: 0,
    max: 4,
});
layout!(playerweapon_t: 32 {
    info: 0,
    owned: 8,
    flags: 12,
    clip_size: 16,
    model_skin: 24,
});
layout!(pspdef_t: 40 {
    state: 0,
    next_state: 8,
    tics: 16,
    sx: 20,
    sy: 24,
    visibility: 28,
    vis_target: 32,
});
layout!(player_t: 3248 {
    pnum: 0,
    cmd: 4,
    playerstate: 20,
    playerflags: 24,
    mo: 32,
    playername: 40,
    actual_speed: 72,
    viewz: 76,
    viewheight: 80,
    deltaviewheight: 84,
    std_viewheight: 88,
    bob: 92,
    kick_offset: 96,
    zoom_fov: 100,
    health: 104,
    armours: 108,
    armour_types: 128,
    totalarmour: 168,
    powers: 172,
    keep_powers: 236,
    cards: 240,
    ready_wp: 244,
    pending_wp: 248,
    weapons: 256,
    key_choices: 2304,
    avail_weapons: 2344,
    ammo: 2384,
    attackdown: 2512,
    usedown: 2514,
    actiondown: 2515,
    cheats: 2520,
    refire: 2524,
    frags: 2528,
    totalfrags: 2532,
    killcount: 2536,
    itemcount: 2540,
    secretcount: 2544,
    leveltime: 2548,
    damagecount: 2552,
    bonuscount: 2556,
    attacker: 2560,
    damage_pain: 2568,
    extralight: 2572,
    flash: 2576,
    effect_colourmap: 2584,
    effect_left: 2592,
    psprites: 2600,
    action_psp: 2760,
    jumpwait: 2764,
    idlewait: 2768,
    splashwait: 2772,
    air_in_lungs: 2776,
    underwater: 2780,
    swimming: 2781,
    wet_feet: 2782,
    grin_count: 2784,
    attackdown_count: 2788,
    face_index: 2792,
    face_count: 2796,
    remember_atk: 2800,
    weapon_last_frame: 2808,
    consistency: 2812,
    in_cmds: 2836,
    out_cmds: 3028,
    in_tic: 3220,
    node: 3224,
    builder: 3232,
    build_data: 3240,
});
