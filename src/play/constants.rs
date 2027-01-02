//! Enumerations of the engine which the simulation uses.
//!
//! The same as in the headers in `cpp/src/` and `cpp/ddf/`, where the comments are
//! until no C++ code uses them any more.  Made from the debug information of the
//! C++ compiler.

#![allow(non_upper_case_globals)]

use std::ffi::{c_int, c_uint};

use crate::m_math::angle_t;
use crate::play::ddf::line::{
    SCPT_LeftLower, SCPT_LeftMiddle, SCPT_LeftUpper, SCPT_RightLower, SCPT_RightMiddle,
    SCPT_RightUpper,
};
use crate::play::ddf::thing::EF_TRIGGERHAPPY;

// #define in cpp/src/dm_defs.h

/// State updates, number of tics / second.
pub const TICRATE: c_int = 35;

pub const VISIBLE: f32 = 1.0;
pub const VISSTEP: f32 = 1.0 / 256.0;
pub const INVISIBLE: f32 = 0.0;

// #define in cpp/ddf/thing.h

pub const EF_SIMPLEARMOUR: c_int = EF_TRIGGERHAPPY;

// #define in cpp/ddf/states.h

/// The state which removes an object.
pub const S_NULL: c_int = 0;

// #define in cpp/ddf/types.h

pub const ANG45: angle_t = 0x2000_0000;
pub const ANG90: angle_t = 0x4000_0000;
pub const ANG180: angle_t = 0x8000_0000;
pub const ANG270: angle_t = 0xc000_0000;

// enums in cpp/src/e_ticcmd.h

/// Press "Fire".
pub const BT_ATTACK: u8 = 1;
/// Use button, to open doors, activate switches.
pub const BT_USE: u8 = 2;
/// Flag, weapon change pending.  If true, the next 4 bits hold weapon num.
pub const BT_CHANGE: u8 = 4;
/// The 4bit weapon mask and shift, convenience.
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32 + 64;
pub const BT_WEAPONSHIFT: c_int = 3;
pub const EBT_CENTER: u8 = 4;
pub const EBT_SECONDATK: u8 = 8;
pub const EBT_ZOOM: u8 = 16;
pub const EBT_RELOAD: u8 = 32;
pub const EBT_ACTION1: u8 = 64;
pub const EBT_ACTION2: u8 = 128;

// #define in cpp/ddf/line.h

pub const FLO_UNUSED: f32 = 3.18081979;

pub const SCPT_RIGHT: c_int = SCPT_RightUpper | SCPT_RightMiddle | SCPT_RightLower;
pub const SCPT_LEFT: c_int = SCPT_LeftUpper | SCPT_LeftMiddle | SCPT_LeftLower;

// #define in cpp/src/dm_structs.h

/// Indicate a leaf.
pub const NF_V5_SUBSECTOR: c_uint = 1 << 31;

// cpp/ddf/level.h

// `mapsettings_e`

pub const MPF_None: c_int = 0x0;
pub const MPF_Jumping: c_int = 0x1;
pub const MPF_Mlook: c_int = 0x2;
pub const MPF_Cheats: c_int = 0x8;
pub const MPF_ItemRespawn: c_int = 0x10;
pub const MPF_FastParm: c_int = 0x20;
pub const MPF_ResRespawn: c_int = 0x40;
pub const MPF_StretchSky: c_int = 0x80;
pub const MPF_True3D: c_int = 0x100;
pub const MPF_Stomp: c_int = 0x200;
pub const MPF_MoreBlood: c_int = 0x400;
pub const MPF_Respawn: c_int = 0x800;
pub const MPF_AutoAim: c_int = 0x1000;
pub const MPF_AutoAimMlook: c_int = 0x2000;
pub const MPF_ResetPlayer: c_int = 0x4000;
pub const MPF_Extras: c_int = 0x8000;
pub const MPF_LimitZoom: c_int = 0x10000;
pub const MPF_Shadows: c_int = 0x20000;
pub const MPF_Halos: c_int = 0x40000;
pub const MPF_Crouching: c_int = 0x80000;
pub const MPF_Kicking: c_int = 0x100000;
pub const MPF_BoomCompat: c_int = 0x200000;
pub const MPF_WeaponSwitch: c_int = 0x400000;
pub const MPF_NoMonsters: c_int = 0x800000;
pub const MPF_PassMissile: c_int = 0x1000000;
pub const MPF_TeamDamage: c_int = 0x2000000;

// `intermission_style_e`

pub const WISTYLE_Doom: c_int = 0;
pub const WISTYLE_None: c_int = 1;

// cpp/ddf/image.h

// `image_namespace_e`

pub const INS_Graphic: c_int = 0;
pub const INS_Texture: c_int = 1;
pub const INS_Flat: c_int = 2;
pub const INS_Sprite: c_int = 3;

// `imagedata_type_e`

pub const IMGDT_Colour: c_int = 0;
pub const IMGDT_Builtin: c_int = 1;
pub const IMGDT_File: c_int = 2;
pub const IMGDT_Lump: c_int = 3;

// `builtin_image_e`

pub const BLTIM_Quadratic: c_int = 0;
pub const BLTIM_Linear: c_int = 1;
pub const BLTIM_Shadow: c_int = 2;

// `image_special_e`

pub const IMGSP_None: c_int = 0x0;
pub const IMGSP_NoAlpha: c_int = 0x1;
pub const IMGSP_Mip: c_int = 0x2;
pub const IMGSP_NoMip: c_int = 0x4;
pub const IMGSP_Clamp: c_int = 0x8;
pub const IMGSP_Smooth: c_int = 0x10;
pub const IMGSP_NoSmooth: c_int = 0x20;
pub const IMGSP_Crosshair: c_int = 0x40;

// `image_fix_trans_e`

pub const FIXTRN_None: c_int = 0;
pub const FIXTRN_Blacken: c_int = 1;

// `L_image_format_e`

pub const LIF_PNG: c_int = 0;
pub const LIF_JPEG: c_int = 1;
pub const LIF_TGA: c_int = 2;

// cpp/src/dm_defs.h

// `gamestate_e`

pub const GS_NOTHING: c_int = 0;
pub const GS_TITLESCREEN: c_int = 1;
pub const GS_LEVEL: c_int = 2;
pub const GS_INTERMISSION: c_int = 3;
pub const GS_FINALE: c_int = 4;

// `skill_t`

pub const sk_invalid: c_int = -1;
pub const sk_baby: c_int = 0;
pub const sk_easy: c_int = 1;
pub const sk_medium: c_int = 2;
pub const sk_hard: c_int = 3;
pub const sk_nightmare: c_int = 4;
pub const sk_numtypes: c_int = 5;

// `autoaim_t`

pub const AA_OFF: c_int = 0;
pub const AA_ON: c_int = 1;
pub const AA_MLOOK: c_int = 2;

// cpp/src/dm_data.h

// `lineflag_e`

pub const MLF_Blocking: c_int = 0x1;
pub const MLF_BlockMonsters: c_int = 0x2;
pub const MLF_TwoSided: c_int = 0x4;
pub const MLF_UpperUnpegged: c_int = 0x8;
pub const MLF_LowerUnpegged: c_int = 0x10;
pub const MLF_Secret: c_int = 0x20;
pub const MLF_SoundBlock: c_int = 0x40;
pub const MLF_DontDraw: c_int = 0x80;
pub const MLF_Mapped: c_int = 0x100;
pub const MLF_PassThru: c_int = 0x200;
pub const MLF_ShootBlock: c_int = 0x800;
pub const MLF_SightBlock: c_int = 0x1000;
pub const MLF_Mirror: c_int = 0x10000;

// `sectorflag_e`

pub const MSF_DamageMask: c_int = 0x60;
pub const MSF_Secret: c_int = 0x80;
pub const MSF_Friction: c_int = 0x100;
pub const MSF_Push: c_int = 0x200;
pub const MSF_NoSounds: c_int = 0x400;
pub const MSF_QuietPlane: c_int = 0x800;

// cpp/src/dm_state.h

// `invulfx_type_e`

pub const INVULFX_Simple: c_int = 0;
pub const INVULFX_Complex: c_int = 1;
pub const INVULFX_Textured: c_int = 2;
pub const NUM_INVULFX: c_int = 3;

// cpp/src/e_player.h

// `playerstate_e`

pub const PST_LIVE: c_int = 0;
pub const PST_DEAD: c_int = 1;
pub const PST_REBORN: c_int = 2;

// `playerflag_e`

pub const PFL_Zero: c_int = 0x0;
pub const PFL_Console: c_int = 0x1;
pub const PFL_Display: c_int = 0x2;
pub const PFL_Bot: c_int = 0x4;
pub const PFL_Network: c_int = 0x8;
pub const PFL_Demo: c_int = 0x10;
pub const PFL_NOPLAYER: c_int = 0xffff;

// `cheat_t`

pub const CF_NOCLIP: c_int = 1;
pub const CF_GODMODE: c_int = 2;

// `weapon_selection_e`

pub const WPSEL_NoChange: c_int = -2;
pub const WPSEL_None: c_int = -1;

// cpp/src/g_game.h

// `gameaction_e`

pub const ga_nothing: c_int = 0;
pub const ga_newgame: c_int = 1;
pub const ga_loadlevel: c_int = 2;
pub const ga_loadgame: c_int = 3;
pub const ga_savegame: c_int = 4;
pub const ga_playdemo: c_int = 5;
pub const ga_recorddemo: c_int = 6;
pub const ga_intermission: c_int = 7;
pub const ga_finale: c_int = 8;
pub const ga_endgame: c_int = 9;

// cpp/src/r_defs.h

// `slopetype_t`

pub const ST_HORIZONTAL: c_int = 0;
pub const ST_VERTICAL: c_int = 1;
pub const ST_POSITIVE: c_int = 2;
pub const ST_NEGATIVE: c_int = 3;

// cpp/src/r_image.h

// `image_opacity_e`

pub const OPAC_Unknown: c_int = 0;
pub const OPAC_Solid: c_int = 1;
pub const OPAC_Masked: c_int = 2;
pub const OPAC_Complex: c_int = 3;

// `image_lookup_flags_e`

pub const ILF_Null: c_int = 0x1;
pub const ILF_Exact: c_int = 0x2;
pub const ILF_NoNew: c_int = 0x4;
pub const ILF_Font: c_int = 0x8;

// `image_source_e`

pub const IMSRC_Graphic: c_int = 0;
pub const IMSRC_Raw320x200: c_int = 1;
pub const IMSRC_Sprite: c_int = 2;
pub const IMSRC_Flat: c_int = 3;
pub const IMSRC_Texture: c_int = 4;
pub const IMSRC_User: c_int = 5;
pub const IMSRC_TX_HI: c_int = 6;
pub const IMSRC_Dummy: c_int = 7;

// cpp/src/p_mobj.h

// `dirtype_e`

pub const DI_EAST: c_int = 0;
pub const DI_NORTHEAST: c_int = 1;
pub const DI_NORTH: c_int = 2;
pub const DI_NORTHWEST: c_int = 3;
pub const DI_WEST: c_int = 4;
pub const DI_SOUTHWEST: c_int = 5;
pub const DI_SOUTH: c_int = 6;
pub const DI_SOUTHEAST: c_int = 7;
pub const DI_NODIR: c_int = 8;
pub const DI_SLOWTURN: c_int = 9;
pub const DI_FASTTURN: c_int = 10;
pub const DI_WALKING: c_int = 11;
pub const DI_EVASIVE: c_int = 12;

// cpp/src/p_local.h

// `check_sec_move_e`

pub const CHKMOV_Ok: c_int = 0;
pub const CHKMOV_Crush: c_int = 1;
pub const CHKMOV_Nope: c_int = 2;

// cpp/src/s_sound.h

// `sound_category_e`

pub const SNCAT_UI: c_int = 0;
pub const SNCAT_Player: c_int = 1;
pub const SNCAT_Weapon: c_int = 2;
pub const SNCAT_Opponent: c_int = 3;
pub const SNCAT_Monster: c_int = 4;
pub const SNCAT_Object: c_int = 5;
pub const SNCAT_Level: c_int = 6;
pub const SNCAT_NUMTYPES: c_int = 7;

// `fx_flag_e`

pub const FX_NORMAL: c_int = 0x0;
pub const FX_Boss: c_int = 0x2;
pub const FX_Single: c_int = 0x4;
pub const FX_Precious: c_int = 0x8;

// cpp/src/p_spec.h

// `bwhere_e`

pub const BWH_None: c_int = 0;
pub const BWH_Top: c_int = 1;
pub const BWH_Middle: c_int = 2;
pub const BWH_Bottom: c_int = 3;

// `plane_dir_e`

pub const DIRECTION_UP: c_int = 1;
pub const DIRECTION_WAIT: c_int = 0;
pub const DIRECTION_DOWN: c_int = -1;
pub const DIRECTION_STASIS: c_int = -2;
