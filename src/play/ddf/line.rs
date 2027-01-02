//! Line and sector definitions.
//!
//! The same as in `cpp/ddf/line.h`, where the comments are until no C++ code uses them any
//! more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types, non_upper_case_globals)]

use std::ffi::{c_int, c_uint};

use crate::m_math::angle_t;
use crate::play::ddf::thing::{damage_c, mobjtype_c};
use crate::play::ddf::{lumpname_c, sfx_t, strent_c};
use crate::play::layout;
use crate::play::ddf::colormap::colourmap_c;

// `trigger_e`

pub const line_none: c_int = 0;
pub const line_shootable: c_int = 1;
pub const line_walkable: c_int = 2;
pub const line_pushable: c_int = 3;
pub const line_manual: c_int = 4;
pub const line_Any: c_int = 5;

// `trigacttype_e`

pub const trig_none: c_int = 0x0;
pub const trig_player: c_int = 0x1;
pub const trig_monster: c_int = 0x2;
pub const trig_other: c_int = 0x4;
pub const trig_nobot: c_int = 0x8;

// `heightref_e`

pub const REF_Absolute: c_int = 0;
pub const REF_Current: c_int = 1;
pub const REF_Surrounding: c_int = 2;
pub const REF_LowestLoTexture: c_int = 3;
pub const REF_Trigger: c_int = 4;
pub const REF_MASK: c_int = 255;
pub const REF_CEILING: c_int = 256;
pub const REF_HIGHEST: c_int = 512;
pub const REF_NEXT: c_int = 1024;
pub const REF_INCLUDE: c_int = 2048;

// `movetype_e`

pub const mov_undefined: c_int = 0;
pub const mov_Once: c_int = 1;
pub const mov_MoveWaitReturn: c_int = 2;
pub const mov_Continuous: c_int = 3;
pub const mov_Plat: c_int = 4;
pub const mov_Stairs: c_int = 5;
pub const mov_Stop: c_int = 6;
pub const mov_Toggle: c_int = 7;
pub const mov_Elevator: c_int = 8;

// `keys_e`

pub const KF_NONE: c_int = 0x0;
pub const KF_BlueCard: c_int = 0x1;
pub const KF_YellowCard: c_int = 0x2;
pub const KF_RedCard: c_int = 0x4;
pub const KF_GreenCard: c_int = 0x8;
pub const KF_BlueSkull: c_int = 0x10;
pub const KF_YellowSkull: c_int = 0x20;
pub const KF_RedSkull: c_int = 0x40;
pub const KF_GreenSkull: c_int = 0x80;
pub const KF_GoldKey: c_int = 0x100;
pub const KF_SilverKey: c_int = 0x200;
pub const KF_BrassKey: c_int = 0x400;
pub const KF_CopperKey: c_int = 0x800;
pub const KF_SteelKey: c_int = 0x1000;
pub const KF_WoodenKey: c_int = 0x2000;
pub const KF_FireKey: c_int = 0x4000;
pub const KF_WaterKey: c_int = 0x8000;
pub const KF_STRICTLY_ALL: c_int = 0x10000;
pub const KF_BOOM_SKCK: c_int = 0x20000;
pub const KF_CARDS: c_int = 0xf;
pub const KF_SKULLS: c_int = 0xf0;
pub const KF_MASK: c_int = 0xffff;

// `exittype_e`

pub const EXIT_None: c_int = 0;
pub const EXIT_Normal: c_int = 1;
pub const EXIT_Secret: c_int = 2;
pub const EXIT_Hub: c_int = 3;

// `when_appear_e`

pub const WNAP_None: c_int = 0x0;
pub const WNAP_SkillLevel1: c_int = 0x1;
pub const WNAP_SkillLevel2: c_int = 0x2;
pub const WNAP_SkillLevel3: c_int = 0x4;
pub const WNAP_SkillLevel4: c_int = 0x8;
pub const WNAP_SkillLevel5: c_int = 0x10;
pub const WNAP_Single: c_int = 0x100;
pub const WNAP_Coop: c_int = 0x200;
pub const WNAP_DeathMatch: c_int = 0x400;
pub const WNAP_SkillBits: c_int = 0x1f;
pub const WNAP_NetBits: c_int = 0x700;

// `extrafloor_type_e`

pub const EXFL_None: c_int = 0x0;
pub const EXFL_Present: c_int = 0x1;
pub const EXFL_Thick: c_int = 0x2;
pub const EXFL_Liquid: c_int = 0x4;
pub const EXFL_SeeThrough: c_int = 0x10;
pub const EXFL_Water: c_int = 0x20;
pub const EXFL_Flooder: c_int = 0x40;
pub const EXFL_NoShade: c_int = 0x80;
pub const EXFL_SideUpper: c_int = 0x100;
pub const EXFL_SideLower: c_int = 0x200;
pub const EXFL_SideMidY: c_int = 0x800;
pub const EXFL_BoomTex: c_int = 0x1000;

// `extrafloor_control_e`

pub const EFCTL_None: c_int = 0;
pub const EFCTL_Remove: c_int = 1;

// `slidetype_e`

pub const SLIDE_None: c_int = 0;
pub const SLIDE_Left: c_int = 1;
pub const SLIDE_Right: c_int = 2;
pub const SLIDE_Center: c_int = 3;

// `teleportspecial_e`

pub const TELSP_None: c_int = 0x0;
pub const TELSP_Relative: c_int = 0x1;
pub const TELSP_SameHeight: c_int = 0x2;
pub const TELSP_SameSpeed: c_int = 0x4;
pub const TELSP_SameOffset: c_int = 0x8;
pub const TELSP_SameAbsDir: c_int = 0x10;
pub const TELSP_Rotate: c_int = 0x20;
pub const TELSP_Line: c_int = 0x100;
pub const TELSP_Flipped: c_int = 0x200;
pub const TELSP_Silent: c_int = 0x400;

// `lighttype_e`

pub const LITE_None: c_int = 0;
pub const LITE_Set: c_int = 1;
pub const LITE_Fade: c_int = 2;
pub const LITE_FireFlicker: c_int = 3;
pub const LITE_Glow: c_int = 4;
pub const LITE_Flash: c_int = 5;
pub const LITE_Strobe: c_int = 6;

// `line_effect_type_e`

pub const LINEFX_NONE: c_int = 0x0;
pub const LINEFX_Translucency: c_int = 0x1;
pub const LINEFX_VectorScroll: c_int = 0x2;
pub const LINEFX_OffsetScroll: c_int = 0x4;
pub const LINEFX_Scale: c_int = 0x8;
pub const LINEFX_Skew: c_int = 0x10;
pub const LINEFX_LightWall: c_int = 0x20;
pub const LINEFX_UnblockThings: c_int = 0x40;
pub const LINEFX_BlockShots: c_int = 0x80;
pub const LINEFX_BlockSight: c_int = 0x100;

// `sector_effect_type_e`

pub const SECTFX_None: c_int = 0x0;
pub const SECTFX_LightFloor: c_int = 0x1;
pub const SECTFX_LightCeiling: c_int = 0x2;
pub const SECTFX_ScrollFloor: c_int = 0x4;
pub const SECTFX_ScrollCeiling: c_int = 0x8;
pub const SECTFX_PushThings: c_int = 0x10;
pub const SECTFX_ResetFloor: c_int = 0x40;
pub const SECTFX_ResetCeiling: c_int = 0x80;
pub const SECTFX_ScaleFloor: c_int = 0x100;
pub const SECTFX_ScaleCeiling: c_int = 0x200;
pub const SECTFX_AlignFloor: c_int = 0x400;
pub const SECTFX_AlignCeiling: c_int = 0x800;
pub const SECTFX_SetFriction: c_int = 0x1000;
pub const SECTFX_WindForce: c_int = 0x2000;
pub const SECTFX_CurrentForce: c_int = 0x4000;
pub const SECTFX_PointForce: c_int = 0x8000;

// `portal_effect_type_e`

pub const PORTFX_None: c_int = 0x0;
pub const PORTFX_Standard: c_int = 0x1;
pub const PORTFX_Mirror: c_int = 0x2;
pub const PORTFX_Camera: c_int = 0x4;

// `slope_type_e`

pub const SLP_NONE: c_int = 0;
pub const SLP_DetailFloor: c_int = 1;
pub const SLP_DetailCeiling: c_int = 2;

// `scroll_part_e`

pub const SCPT_None: c_int = 0x0;
pub const SCPT_RightUpper: c_int = 0x1;
pub const SCPT_RightMiddle: c_int = 0x2;
pub const SCPT_RightLower: c_int = 0x4;
pub const SCPT_LeftUpper: c_int = 0x10;
pub const SCPT_LeftMiddle: c_int = 0x20;
pub const SCPT_LeftLower: c_int = 0x40;
pub const SCPT_LeftRevX: c_int = 0x100;
pub const SCPT_LeftRevY: c_int = 0x200;

// `line_special_e`

pub const LINSP_None: c_int = 0x0;
pub const LINSP_MustReach: c_int = 0x1;
pub const LINSP_SwitchSeparate: c_int = 0x2;
pub const LINSP_BackSector: c_int = 0x4;

// `sector_flag_e`

pub const SECSP_None: c_int = 0x0;
pub const SECSP_WholeRegion: c_int = 0x1;
pub const SECSP_Proportional: c_int = 0x2;
pub const SECSP_PushAll: c_int = 0x8;
pub const SECSP_PushConstant: c_int = 0x10;
pub const SECSP_AirLess: c_int = 0x20;
pub const SECSP_Swimming: c_int = 0x40;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct movplanedef_c {
    pub r#type: c_int,
    pub is_ceiling: bool,
    pub speed_up: f32,
    pub speed_down: f32,
    pub destref: c_int,
    pub dest: f32,
    pub otherref: c_int,
    pub other: f32,
    pub tex: lumpname_c,
    pub crush_damage: c_int,
    pub wait: c_int,
    pub prewait: c_int,
    pub sfxstart: *mut sfx_t,
    pub sfxup: *mut sfx_t,
    pub sfxdown: *mut sfx_t,
    pub sfxstop: *mut sfx_t,
    pub scroll_angle: angle_t,
    pub scroll_speed: f32,
    pub ignore_texture: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sliding_door_c {
    pub r#type: c_int,
    pub speed: f32,
    pub wait: c_int,
    pub see_through: bool,
    pub distance: f32,
    pub sfx_start: *mut sfx_t,
    pub sfx_open: *mut sfx_t,
    pub sfx_close: *mut sfx_t,
    pub sfx_stop: *mut sfx_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct donutdef_c {
    pub dodonut: bool,
    pub d_sfxin: *mut sfx_t,
    pub d_sfxinstop: *mut sfx_t,
    pub d_sfxout: *mut sfx_t,
    pub d_sfxoutstop: *mut sfx_t,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct teleportdef_c {
    pub teleport: bool,
    pub inspawnobj: *const mobjtype_c,
    pub inspawnobj_ref: strent_c,
    pub outspawnobj: *const mobjtype_c,
    pub outspawnobj_ref: strent_c,
    pub delay: c_int,
    pub special: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ladderdef_c {
    pub height: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct lightdef_c {
    pub r#type: c_int,
    pub level: c_int,
    pub chance: f32,
    pub darktime: c_int,
    pub brighttime: c_int,
    pub sync: c_int,
    pub step: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct extrafloordef_c {
    pub r#type: c_int,
    pub control: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct linetype_c {
    pub number: c_int,
    pub newtrignum: c_int,
    pub r#type: c_int,
    pub obj: c_int,
    pub keys: c_int,
    pub count: c_int,
    pub f: movplanedef_c,
    pub c: movplanedef_c,
    pub d: donutdef_c,
    pub s: sliding_door_c,
    pub ladder: ladderdef_c,
    pub t: teleportdef_c,
    pub l: lightdef_c,
    pub e_exit: c_int,
    pub hub_exit: c_int,
    pub s_xspeed: f32,
    pub s_yspeed: f32,
    pub scroll_parts: c_int,
    pub failedmessage: strent_c,
    pub failed_sfx: *mut sfx_t,
    pub use_colourmap: *const colourmap_c,
    pub gravity: f32,
    pub friction: f32,
    pub viscosity: f32,
    pub drag: f32,
    pub ambient_sfx: *mut sfx_t,
    pub activate_sfx: *mut sfx_t,
    pub music: c_int,
    pub autoline: bool,
    pub singlesided: bool,
    pub ef: extrafloordef_c,
    pub translucency: f32,
    pub appear: c_int,
    pub special_flags: c_int,
    pub trigger_effect: c_int,
    pub line_effect: c_int,
    pub line_parts: c_int,
    pub sector_effect: c_int,
    pub portal_effect: c_int,
    pub slope_type: c_int,
    pub fx_color: c_uint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sectortype_c {
    pub number: c_int,
    pub secret: bool,
    pub crush: bool,
    pub hub: bool,
    pub gravity: f32,
    pub friction: f32,
    pub viscosity: f32,
    pub drag: f32,
    pub f: movplanedef_c,
    pub c: movplanedef_c,
    pub l: lightdef_c,
    pub damage: damage_c,
    pub special_flags: c_int,
    pub e_exit: c_int,
    pub use_colourmap: *const colourmap_c,
    pub ambient_sfx: *mut sfx_t,
    pub splash_sfx: *mut sfx_t,
    pub appear: c_int,
    pub push_speed: f32,
    pub push_zspeed: f32,
    pub push_angle: angle_t,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(movplanedef_c: 104 {
    r#type: 0,
    is_ceiling: 4,
    speed_up: 8,
    speed_down: 12,
    destref: 16,
    dest: 20,
    otherref: 24,
    other: 28,
    tex: 32,
    crush_damage: 44,
    wait: 48,
    prewait: 52,
    sfxstart: 56,
    sfxup: 64,
    sfxdown: 72,
    sfxstop: 80,
    scroll_angle: 88,
    scroll_speed: 92,
    ignore_texture: 96,
});
layout!(sliding_door_c: 56 {
    r#type: 0,
    speed: 4,
    wait: 8,
    see_through: 12,
    distance: 16,
    sfx_start: 24,
    sfx_open: 32,
    sfx_close: 40,
    sfx_stop: 48,
});
layout!(donutdef_c: 40 {
    dodonut: 0,
    d_sfxin: 8,
    d_sfxinstop: 16,
    d_sfxout: 24,
    d_sfxoutstop: 32,
});
layout!(teleportdef_c: 48 {
    teleport: 0,
    inspawnobj: 8,
    inspawnobj_ref: 16,
    outspawnobj: 24,
    outspawnobj_ref: 32,
    delay: 40,
    special: 44,
});
layout!(ladderdef_c: 4 {
    height: 0,
});
layout!(lightdef_c: 28 {
    r#type: 0,
    level: 4,
    chance: 8,
    darktime: 12,
    brighttime: 16,
    sync: 20,
    step: 24,
});
layout!(extrafloordef_c: 8 {
    r#type: 0,
    control: 4,
});
layout!(linetype_c: 544 {
    number: 0,
    newtrignum: 4,
    r#type: 8,
    obj: 12,
    keys: 16,
    count: 20,
    f: 24,
    c: 128,
    d: 232,
    s: 272,
    ladder: 328,
    t: 336,
    l: 384,
    e_exit: 412,
    hub_exit: 416,
    s_xspeed: 420,
    s_yspeed: 424,
    scroll_parts: 428,
    failedmessage: 432,
    failed_sfx: 440,
    use_colourmap: 448,
    gravity: 456,
    friction: 460,
    viscosity: 464,
    drag: 468,
    ambient_sfx: 472,
    activate_sfx: 480,
    music: 488,
    autoline: 492,
    singlesided: 493,
    ef: 496,
    translucency: 504,
    appear: 508,
    special_flags: 512,
    trigger_effect: 516,
    line_effect: 520,
    line_parts: 524,
    sector_effect: 528,
    portal_effect: 532,
    slope_type: 536,
    fx_color: 540,
});
layout!(sectortype_c: 392 {
    number: 0,
    secret: 4,
    crush: 5,
    hub: 6,
    gravity: 8,
    friction: 12,
    viscosity: 16,
    drag: 20,
    f: 24,
    c: 128,
    l: 232,
    damage: 264,
    special_flags: 344,
    e_exit: 348,
    use_colourmap: 352,
    ambient_sfx: 360,
    splash_sfx: 368,
    appear: 376,
    push_speed: 380,
    push_zspeed: 384,
    push_angle: 388,
});
