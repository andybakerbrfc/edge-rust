//! Thing definitions.
//!
//! The same as in `cpp/ddf/thing.h`, where the comments are until no C++ code uses them any
//! more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types, non_upper_case_globals)]

use std::ffi::{c_char, c_int, c_uint, c_void};

use crate::m_math::angle_t;
use crate::play::ddf::attack::atkdef_c;
use crate::play::ddf::weapon::weapondef_c;
use crate::play::ddf::{sfx_t, strent_c, vector_t};
use crate::play::layout;
use crate::play::ddf::colormap::colourmap_c;

// `mobjflag_t`

pub const MF_SPECIAL: c_int = 0x1;
pub const MF_SOLID: c_int = 0x2;
pub const MF_SHOOTABLE: c_int = 0x4;
pub const MF_NOSECTOR: c_int = 0x8;
pub const MF_NOBLOCKMAP: c_int = 0x10;
pub const MF_AMBUSH: c_int = 0x20;
pub const MF_JUSTHIT: c_int = 0x40;
pub const MF_JUSTATTACKED: c_int = 0x80;
pub const MF_SPAWNCEILING: c_int = 0x100;
pub const MF_NOGRAVITY: c_int = 0x200;
pub const MF_DROPOFF: c_int = 0x400;
pub const MF_PICKUP: c_int = 0x800;
pub const MF_NOCLIP: c_int = 0x1000;
pub const MF_SLIDE: c_int = 0x2000;
pub const MF_FLOAT: c_int = 0x4000;
pub const MF_TELEPORT: c_int = 0x8000;
pub const MF_MISSILE: c_int = 0x10000;
pub const MF_DROPPED: c_int = 0x20000;
pub const MF_FUZZY: c_int = 0x40000;
pub const MF_NOBLOOD: c_int = 0x80000;
pub const MF_CORPSE: c_int = 0x100000;
pub const MF_INFLOAT: c_int = 0x200000;
pub const MF_COUNTKILL: c_int = 0x400000;
pub const MF_COUNTITEM: c_int = 0x800000;
pub const MF_SKULLFLY: c_int = 0x1000000;
pub const MF_NOTDMATCH: c_int = 0x2000000;
pub const MF_STEALTH: c_int = 0x4000000;
pub const MF_TOUCHY: c_int = 0x10000000;

// `mobjextendedflag_t`

pub const EF_EXPLODEIMMUNE: c_int = 0x1;
pub const EF_LESSVIS: c_int = 0x2;
pub const EF_NORESPAWN: c_int = 0x4;
pub const EF_NOGRAVKILL: c_int = 0x8;
pub const EF_DISLOYALTYPE: c_int = 0x10;
pub const EF_OWNATTACKHURTS: c_int = 0x20;
pub const EF_FIRSTCHECK: c_int = 0x40;
pub const EF_TRIGGERHAPPY: c_int = 0x100;
pub const EF_NEVERTARGET: c_int = 0x200;
pub const EF_NOGRUDGE: c_int = 0x400;
pub const EF_NORESURRECT: c_int = 0x1000;
pub const EF_BOUNCE: c_int = 0x2000;
pub const EF_EDGEWALKER: c_int = 0x4000;
pub const EF_GRAVFALL: c_int = 0x8000;
pub const EF_CLIMBABLE: c_int = 0x10000;
pub const EF_WATERWALKER: c_int = 0x20000;
pub const EF_MONSTER: c_int = 0x40000;
pub const EF_CROSSLINES: c_int = 0x80000;
pub const EF_NOFRICTION: c_int = 0x100000;
pub const EF_EXTRA: c_int = 0x200000;
pub const EF_JUSTBOUNCED: c_int = 0x400000;
pub const EF_USABLE: c_int = 0x800000;
pub const EF_BLOCKSHOTS: c_int = 0x1000000;
pub const EF_CROUCHING: c_int = 0x2000000;
pub const EF_TUNNEL: c_int = 0x4000000;
pub const EF_GIBBED: c_int = 0x10000000;
pub const EF_ALWAYSLOUD: c_int = 0x20000000;

// `mobjhyperflag_t`

pub const HF_FORCEPICKUP: c_int = 0x1;
pub const HF_SIDEIMMUNE: c_int = 0x2;
pub const HF_SIDEGHOST: c_int = 0x4;
pub const HF_ULTRALOYAL: c_int = 0x8;
pub const HF_NOZBUFFER: c_int = 0x10;
pub const HF_HOVER: c_int = 0x20;
pub const HF_PUSHABLE: c_int = 0x40;
pub const HF_POINT_FORCE: c_int = 0x80;
pub const HF_PASSMISSILE: c_int = 0x100;
pub const HF_INVULNERABLE: c_int = 0x200;
pub const HF_VAMPIRE: c_int = 0x400;
pub const HF_QUADRATIC_COMPAT: c_int = 0x800;
pub const HF_OLD_AVATAR: c_int = 0x1000;
pub const HF_NO_AUTOAIM: c_int = 0x2000;
pub const HF_WAIT_UNTIL_DEAD: c_int = 0x4000;
pub const HF_TILT: c_int = 0x8000;

// `benefit_type_e`

pub const BENEFIT_None: c_int = 0;
pub const BENEFIT_Ammo: c_int = 1;
pub const BENEFIT_AmmoLimit: c_int = 2;
pub const BENEFIT_Weapon: c_int = 3;
pub const BENEFIT_Key: c_int = 4;
pub const BENEFIT_Health: c_int = 5;
pub const BENEFIT_Armour: c_int = 6;
pub const BENEFIT_Powerup: c_int = 7;

// `ammotype_e`

pub const AM_DontCare: c_int = -2;
pub const AM_NoAmmo: c_int = -1;
pub const AM_Bullet: c_int = 0;
pub const AM_Shell: c_int = 1;
pub const AM_Rocket: c_int = 2;
pub const AM_Cell: c_int = 3;
pub const AM_Pellet: c_int = 4;
pub const AM_Nail: c_int = 5;
pub const AM_Grenade: c_int = 6;
pub const AM_Gas: c_int = 7;
pub const AM_9: c_int = 8;
pub const AM_10: c_int = 9;
pub const AM_11: c_int = 10;
pub const AM_12: c_int = 11;
pub const AM_13: c_int = 12;
pub const AM_14: c_int = 13;
pub const AM_15: c_int = 14;
pub const AM_16: c_int = 15;

// `armour_type_e`

pub const ARMOUR_Green: c_int = 0;
pub const ARMOUR_Blue: c_int = 1;
pub const ARMOUR_Purple: c_int = 2;
pub const ARMOUR_Yellow: c_int = 3;
pub const ARMOUR_Red: c_int = 4;
pub const ARMOUR_Total: c_int = 5;

// `power_type_e`

pub const PW_Invulnerable: c_int = 0;
pub const PW_Berserk: c_int = 1;
pub const PW_PartInvis: c_int = 2;
pub const PW_AcidSuit: c_int = 3;
pub const PW_AllMap: c_int = 4;
pub const PW_Infrared: c_int = 5;
pub const PW_Jetpack: c_int = 6;
pub const PW_NightVision: c_int = 7;
pub const PW_Scuba: c_int = 8;
pub const PW_Unused9: c_int = 9;
pub const PW_Unused10: c_int = 10;
pub const PW_Unused11: c_int = 11;
pub const PW_Unused12: c_int = 12;
pub const PW_Unused13: c_int = 13;
pub const PW_Unused14: c_int = 14;
pub const PW_Unused15: c_int = 15;

// `pickup_effect_type_e`

pub const PUFX_None: c_int = 0;
pub const PUFX_PowerupEffect: c_int = 1;
pub const PUFX_ScreenEffect: c_int = 2;
pub const PUFX_SwitchWeapon: c_int = 3;
pub const PUFX_KeepPowerup: c_int = 4;

// `condition_check_type_e`

pub const COND_NONE: c_int = 0;
pub const COND_Health: c_int = 1;
pub const COND_Armour: c_int = 2;
pub const COND_Key: c_int = 3;
pub const COND_Weapon: c_int = 4;
pub const COND_Powerup: c_int = 5;
pub const COND_Ammo: c_int = 6;
pub const COND_Jumping: c_int = 7;
pub const COND_Crouching: c_int = 8;
pub const COND_Swimming: c_int = 9;
pub const COND_Attacking: c_int = 10;
pub const COND_Rampaging: c_int = 11;
pub const COND_Using: c_int = 12;
pub const COND_Action1: c_int = 13;
pub const COND_Action2: c_int = 14;
pub const COND_Walking: c_int = 15;

// `glow_sector_type_e`

pub const GLOW_None: c_int = 0;
pub const GLOW_Floor: c_int = 1;
pub const GLOW_Ceiling: c_int = 2;
pub const GLOW_Wall: c_int = 3;

// `sprite_y_alignment_e`

pub const SPYA_BottomUp: c_int = 0;
pub const SPYA_Middle: c_int = 1;
pub const SPYA_TopDown: c_int = 2;

// `dlight_type_e`

pub const DLITE_None: c_int = 0;
pub const DLITE_Modulate: c_int = 1;
pub const DLITE_Add: c_int = 2;
pub const DLITE_Compat_LIN: c_int = 3;
pub const DLITE_Compat_QUAD: c_int = 4;

/// Ammunition, armour and so on have a number, weapons a definition.
#[repr(C)]
#[derive(Clone, Copy)]
pub union benefit_sub {
    pub r#type: c_int,
    pub weap: *mut weapondef_c,
}

/// As [`benefit_sub`].
pub type pickup_effect_sub = benefit_sub;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct benefit_t {
    pub next: *mut benefit_t,
    pub r#type: c_int,
    pub sub: benefit_sub,
    pub amount: f32,
    pub limit: f32,
}

#[repr(C)]
pub struct condition_check_t {
    pub next: *mut condition_check_t,
    pub negate: bool,
    pub cond_type: c_int,
    pub sub: benefit_sub,
    pub amount: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct damage_c {
    pub nominal: f32,
    pub linear_max: f32,
    pub error: f32,
    pub delay: c_int,
    pub obituary: strent_c,
    pub pain: label_offset_c,
    pub death: label_offset_c,
    pub overkill: label_offset_c,
    pub no_armour: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct dlight_info_c {
    pub r#type: c_int,
    pub shape: strent_c,
    pub radius: f32,
    pub colour: c_uint,
    pub height: f32,
    pub leaky: bool,
    pub cache_data: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct label_offset_c {
    pub label: strent_c,
    pub offset: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pickup_effect_c {
    pub next: *mut pickup_effect_c,
    pub r#type: c_int,
    pub sub: pickup_effect_sub,
    pub slot: c_int,
    pub time: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weakness_info_c {
    pub height: [f32; 2],
    pub angle: [angle_t; 2],
    pub classes: c_int,
    pub multiply: f32,
    pub painchance: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct mobjtype_c {
    pub name: strent_c,
    pub number: c_int,
    pub state_grp: vector_t,
    pub spawn_state: c_int,
    pub idle_state: c_int,
    pub chase_state: c_int,
    pub pain_state: c_int,
    pub missile_state: c_int,
    pub melee_state: c_int,
    pub death_state: c_int,
    pub overkill_state: c_int,
    pub raise_state: c_int,
    pub res_state: c_int,
    pub meander_state: c_int,
    pub bounce_state: c_int,
    pub touch_state: c_int,
    pub gib_state: c_int,
    pub reload_state: c_int,
    pub reactiontime: c_int,
    pub painchance: f32,
    pub spawnhealth: f32,
    pub speed: f32,
    pub float_speed: f32,
    pub radius: f32,
    pub height: f32,
    pub step_size: f32,
    pub mass: f32,
    pub flags: c_int,
    pub extendedflags: c_int,
    pub hyperflags: c_int,
    pub explode_damage: damage_c,
    pub explode_radius: f32,
    pub lose_benefits: *mut benefit_t,
    pub pickup_benefits: *mut benefit_t,
    pub pickup_effects: *mut pickup_effect_c,
    pub pickup_message: *mut c_char,
    pub initial_benefits: *mut benefit_t,
    pub castorder: c_int,
    pub cast_title: strent_c,
    pub respawntime: c_int,
    pub translucency: f32,
    pub minatkchance: f32,
    pub palremap: *const colourmap_c,
    pub jump_delay: c_int,
    pub jumpheight: f32,
    pub crouchheight: f32,
    pub viewheight: f32,
    pub shotheight: f32,
    pub maxfall: f32,
    pub fast: f32,
    pub scale: f32,
    pub aspect: f32,
    pub bounce_speed: f32,
    pub bounce_up: f32,
    pub sight_slope: f32,
    pub sight_angle: angle_t,
    pub ride_friction: f32,
    pub shadow_trans: f32,
    pub seesound: *mut sfx_t,
    pub attacksound: *mut sfx_t,
    pub painsound: *mut sfx_t,
    pub deathsound: *mut sfx_t,
    pub overkill_sound: *mut sfx_t,
    pub activesound: *mut sfx_t,
    pub walksound: *mut sfx_t,
    pub jump_sound: *mut sfx_t,
    pub noway_sound: *mut sfx_t,
    pub oof_sound: *mut sfx_t,
    pub gasp_sound: *mut sfx_t,
    pub fuse: c_int,
    pub reload_shots: c_int,
    pub armour_protect: f32,
    pub armour_deplete: f32,
    pub armour_class: c_int,
    pub side: c_int,
    pub playernum: c_int,
    pub yalign: c_int,
    pub model_skin: c_int,
    pub model_scale: f32,
    pub model_aspect: f32,
    pub model_bias: f32,
    pub lung_capacity: c_int,
    pub gasp_start: c_int,
    pub choke_damage: damage_c,
    pub bobbing: f32,
    pub immunity: c_int,
    pub resistance: c_int,
    pub ghost: c_int,
    pub resist_multiply: f32,
    pub resist_painchance: f32,
    pub closecombat: *const atkdef_c,
    pub rangeattack: *const atkdef_c,
    pub spareattack: *const atkdef_c,
    pub dlight: [dlight_info_c; 2],
    pub glow_type: c_int,
    pub weak: weakness_info_c,
    pub dropitem: *const mobjtype_c,
    pub dropitem_ref: strent_c,
    pub blood: *const mobjtype_c,
    pub blood_ref: strent_c,
    pub respawneffect: *const mobjtype_c,
    pub respawneffect_ref: strent_c,
    pub spitspot: *const mobjtype_c,
    pub spitspot_ref: strent_c,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(benefit_t: 32 {
    next: 0,
    r#type: 8,
    sub: 16,
    amount: 24,
    limit: 28,
});
layout!(damage_c: 80 {
    nominal: 0,
    linear_max: 4,
    error: 8,
    delay: 12,
    obituary: 16,
    pain: 24,
    death: 40,
    overkill: 56,
    no_armour: 72,
});
layout!(dlight_info_c: 40 {
    r#type: 0,
    shape: 8,
    radius: 16,
    colour: 20,
    height: 24,
    leaky: 28,
    cache_data: 32,
});
layout!(label_offset_c: 16 {
    label: 0,
    offset: 8,
});
layout!(pickup_effect_c: 32 {
    next: 0,
    r#type: 8,
    sub: 16,
    slot: 24,
    time: 28,
});
layout!(weakness_info_c: 28 {
    height: 0,
    angle: 8,
    classes: 16,
    multiply: 20,
    painchance: 24,
});
layout!(mobjtype_c: 832 {
    name: 0,
    number: 8,
    state_grp: 16,
    spawn_state: 40,
    idle_state: 44,
    chase_state: 48,
    pain_state: 52,
    missile_state: 56,
    melee_state: 60,
    death_state: 64,
    overkill_state: 68,
    raise_state: 72,
    res_state: 76,
    meander_state: 80,
    bounce_state: 84,
    touch_state: 88,
    gib_state: 92,
    reload_state: 96,
    reactiontime: 100,
    painchance: 104,
    spawnhealth: 108,
    speed: 112,
    float_speed: 116,
    radius: 120,
    height: 124,
    step_size: 128,
    mass: 132,
    flags: 136,
    extendedflags: 140,
    hyperflags: 144,
    explode_damage: 152,
    explode_radius: 232,
    lose_benefits: 240,
    pickup_benefits: 248,
    pickup_effects: 256,
    pickup_message: 264,
    initial_benefits: 272,
    castorder: 280,
    cast_title: 288,
    respawntime: 296,
    translucency: 300,
    minatkchance: 304,
    palremap: 312,
    jump_delay: 320,
    jumpheight: 324,
    crouchheight: 328,
    viewheight: 332,
    shotheight: 336,
    maxfall: 340,
    fast: 344,
    scale: 348,
    aspect: 352,
    bounce_speed: 356,
    bounce_up: 360,
    sight_slope: 364,
    sight_angle: 368,
    ride_friction: 372,
    shadow_trans: 376,
    seesound: 384,
    attacksound: 392,
    painsound: 400,
    deathsound: 408,
    overkill_sound: 416,
    activesound: 424,
    walksound: 432,
    jump_sound: 440,
    noway_sound: 448,
    oof_sound: 456,
    gasp_sound: 464,
    fuse: 472,
    reload_shots: 476,
    armour_protect: 480,
    armour_deplete: 484,
    armour_class: 488,
    side: 492,
    playernum: 496,
    yalign: 500,
    model_skin: 504,
    model_scale: 508,
    model_aspect: 512,
    model_bias: 516,
    lung_capacity: 520,
    gasp_start: 524,
    choke_damage: 528,
    bobbing: 608,
    immunity: 612,
    resistance: 616,
    ghost: 620,
    resist_multiply: 624,
    resist_painchance: 628,
    closecombat: 632,
    rangeattack: 640,
    spareattack: 648,
    dlight: 656,
    glow_type: 736,
    weak: 740,
    dropitem: 768,
    dropitem_ref: 776,
    blood: 784,
    blood_ref: 792,
    respawneffect: 800,
    respawneffect_ref: 808,
    spitspot: 816,
    spitspot_ref: 824,
});

layout!(condition_check_t: 32 {
    next: 0,
    negate: 8,
    cond_type: 12,
    sub: 16,
    amount: 24,
});
