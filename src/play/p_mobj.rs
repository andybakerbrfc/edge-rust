//! Map objects.
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! The same structures as in `cpp/src/p_mobj.h`, where their comments are until
//! no C++ code uses them any more, and a translation of `cpp/src/p_mobj.cc`.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_int};
use std::ptr;

use log::{debug, warn};

use crate::bridge::I_Error;
use crate::m_math::{M_ATan, M_Cos, M_Sin, angle_t};
use crate::play::constants::{
    ANG90, ANG180, ANG270, S_NULL, SNCAT_Monster, SNCAT_Object, SNCAT_Opponent, SNCAT_Player,
    TICRATE, sk_nightmare,
};
use crate::play::cpp::{
    S_StartFX, S_StopFX, bridge_add_total_item, bridge_add_total_kill, bridge_delete_iteminque,
    bridge_delete_mobj, bridge_new_iteminque, bridge_new_mobj, bridge_thing_find_label,
    bridge_thing_state, deathmatch, displayplayer, gameskill, level_flags, players, states,
};
use crate::play::ddf::attack::{AF_NoTriggerLines, atkdef_c};
use crate::play::ddf::line::{
    SECSP_Proportional, SECSP_PushAll, SECSP_PushConstant, SECSP_WholeRegion,
};
use crate::play::ddf::states::{SFF_Model, state_t};
use crate::play::ddf::thing::{
    DLITE_None, EF_BOUNCE, EF_GIBBED, EF_JUSTBOUNCED, EF_MONSTER, EF_NOFRICTION, EF_NORESPAWN,
    EF_TUNNEL, EF_USABLE, MF_AMBUSH, MF_CORPSE, MF_COUNTITEM, MF_COUNTKILL, MF_DROPPED, MF_FLOAT,
    MF_INFLOAT, MF_MISSILE, MF_NOCLIP, MF_NOGRAVITY, MF_SHOOTABLE, MF_SKULLFLY, MF_SLIDE, MF_SOLID,
    MF_SPECIAL, MF_TOUCHY, PW_Jetpack, mobjtype_c,
};
use crate::play::e_player::{MAXPLAYERS, player_t};
use crate::play::opaque::abstract_shader_c;
use crate::play::rad_defs::rad_script_t;
use crate::play::p_action::P_MissileContact;
use crate::play::p_blockmap::{P_SetThingPosition, P_UnsetThingFinally};
use crate::play::p_inter::P_DamageMobj;
use crate::play::p_map::{
    IS_SKY, P_CheckAbsPosition, P_SlideMove, P_TryMove, blockline, for_each_spechit, mobj_hit_sky,
};
use crate::play::p_maputl::{
    P_ApproxDistance_2D, P_ComputeThingGap, P_FindThingGap, P_PointOnDivlineSide,
};
use crate::play::p_spec::P_ShootSpecialLine;
use crate::play::p_tick::leveltime;
use crate::play::p_user::P_PlayerJump;
use crate::play::r_defs::{
    divline_t, line_t, region_properties_t, subsector_t, touch_node_t, vec3_t,
};
use crate::play::r_misc::R_PointToAngle;
use crate::play::{SYS_ASSERT, layout};
use crate::random::{M_Random, P_Random, P_RandomNegPos};

/// Where a thing appears at the start, and again when it respawns.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct spawnpoint_t {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub angle: angle_t,
    pub vertangle: angle_t,
    pub info: *const mobjtype_c,
    pub flags: c_int,
    pub tag: c_int,
}

/// The dynamic light of an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct dlight_state_t {
    pub r: f32,
    pub target: f32,
    pub color: u32,
    pub shader: *mut abstract_shader_c,
}

/// Map Object definition.  In C++, x, y and z come from `position_c`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct mobj_t {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub info: *const mobjtype_c,
    pub angle: angle_t,
    pub vertangle: angle_t,
    pub radius: f32,
    pub height: f32,
    pub mom: vec3_t,
    pub subsector: *mut subsector_t,
    pub props: *mut region_properties_t,
    pub floorz: f32,
    pub ceilingz: f32,
    pub dropoffz: f32,
    pub speed: f32,
    pub fuse: c_int,
    pub health: f32,
    pub tics: c_int,
    pub tic_skip: c_int,
    pub state: *const state_t,
    pub next_state: *const state_t,
    pub flags: c_int,
    pub extendedflags: c_int,
    pub hyperflags: c_int,
    pub model_skin: c_int,
    pub model_last_frame: c_int,
    pub tag: c_int,
    pub movedir: c_int,
    pub movecount: c_int,
    pub reactiontime: c_int,
    pub threshold: c_int,
    pub player: *mut player_t,
    pub lastlook: c_int,
    pub spawnpoint: spawnpoint_t,
    pub origheight: f32,
    pub visibility: f32,
    pub vis_target: f32,
    pub currentattack: *const atkdef_c,
    pub spreadcount: c_int,
    pub validcount: c_int,
    pub refcount: c_int,
    pub source: *mut mobj_t,
    pub target: *mut mobj_t,
    pub tracer: *mut mobj_t,
    pub supportobj: *mut mobj_t,
    pub side: c_int,
    pub above_mo: *mut mobj_t,
    pub below_mo: *mut mobj_t,
    pub ride_dx: f32,
    pub ride_dy: f32,
    pub path_trigger: *mut rad_script_t,
    pub on_ladder: c_int,
    pub dlight: dlight_state_t,
    pub shot_count: c_int,
    pub tunnel_hash: [u32; 2],
    pub lerp_num: i16,
    pub lerp_pos: i16,
    pub lerp_from: vec3_t,
    pub touch_sectors: *mut touch_node_t,
    pub next: *mut mobj_t,
    pub prev: *mut mobj_t,
    pub bnext: *mut mobj_t,
    pub bprev: *mut mobj_t,
    pub snext: *mut mobj_t,
    pub sprev: *mut mobj_t,
    pub dlnext: *mut mobj_t,
    pub dlprev: *mut mobj_t,
}

// Flags of `mobj_t`, from cpp/ddf/thing.h.

// Use these methods to set mobj entries.
// NEVER EVER modify the entries directly.

/// Each one changes the field of `mo`, and the reference counts of the old and the
/// new object.
macro_rules! FUNCTION_BODY {
    ($($name:ident $field:ident)*) => {
        $(
            /// # Safety
            ///
            /// `mo` and its old object must exist.  `ref` can be null.
            pub unsafe fn $name(mo: *mut Self, r#ref: *mut Self) {
                // SAFETY: see above
                unsafe {
                    if !(*mo).$field.is_null() {
                        (*(*mo).$field).refcount -= 1;
                    }
                    (*mo).$field = r#ref;
                    if !(*mo).$field.is_null() {
                        (*(*mo).$field).refcount += 1;
                    }
                }
            }
        )*
    };
}

impl mobj_t {
    FUNCTION_BODY! {
        SetTarget target
        SetSource source
        SetTracer tracer
        SetSupportObj supportobj
        SetAboveMo above_mo
        SetBelowMo below_mo
    }

    /// `P_MobjSetRealSource`.  C++ still has its own one.
    ///
    /// -AJA- This is for missiles that spawn other missiles -- what we
    ///       really want to know is who spawned the original missile
    ///       (the "instigator" of all the mayhem :-).
    ///
    /// # Safety
    ///
    /// The object must exist.  The other one can be null.
    pub unsafe fn SetRealSource(mo: *mut mobj_t, r#ref: *mut mobj_t) {
        let mut source = r#ref;

        // SAFETY: see above
        unsafe {
            while !source.is_null()
                && !(*source).source.is_null()
                && (*source).flags & MF_MISSILE != 0
            {
                source = (*source).source;
            }

            mobj_t::SetSource(mo, source);
        }
    }
}

// The C++ side checks the same numbers, in cpp/src/rust_layout.cc.
layout!(spawnpoint_t: 40 {
    x: 0,
    y: 4,
    z: 8,
    angle: 12,
    vertangle: 16,
    info: 24,
    flags: 32,
    tag: 36,
});
layout!(dlight_state_t: 24 {
    r: 0,
    target: 4,
    color: 8,
    shader: 16,
});
layout!(mobj_t: 464 {
    x: 0,
    y: 4,
    z: 8,
    info: 16,
    angle: 24,
    vertangle: 28,
    radius: 32,
    height: 36,
    mom: 40,
    subsector: 56,
    props: 64,
    floorz: 72,
    ceilingz: 76,
    dropoffz: 80,
    speed: 84,
    fuse: 88,
    health: 92,
    tics: 96,
    tic_skip: 100,
    state: 104,
    next_state: 112,
    flags: 120,
    extendedflags: 124,
    hyperflags: 128,
    model_skin: 132,
    model_last_frame: 136,
    tag: 140,
    movedir: 144,
    movecount: 148,
    reactiontime: 152,
    threshold: 156,
    player: 160,
    lastlook: 168,
    spawnpoint: 176,
    origheight: 216,
    visibility: 220,
    vis_target: 224,
    currentattack: 232,
    spreadcount: 240,
    validcount: 244,
    refcount: 248,
    source: 256,
    target: 264,
    tracer: 272,
    supportobj: 280,
    side: 288,
    above_mo: 296,
    below_mo: 304,
    ride_dx: 312,
    ride_dy: 316,
    path_trigger: 320,
    on_ladder: 328,
    dlight: 336,
    shot_count: 360,
    tunnel_hash: 364,
    lerp_num: 372,
    lerp_pos: 374,
    lerp_from: 376,
    touch_sectors: 392,
    next: 400,
    prev: 408,
    bnext: 416,
    bprev: 424,
    snext: 432,
    sprev: 440,
    dlnext: 448,
    dlprev: 456,
});

/// The height of the middle of an object.
///
/// # Safety
///
/// The object must exist.
pub unsafe fn MO_MIDZ(mo: *const mobj_t) -> f32 {
    // SAFETY: see above
    unsafe { (*mo).z + (*mo).height / 2.0 }
}

// The functions below are a translation of `cpp/src/p_mobj.cc`.
//
// -MH- 1998/07/02  "shootupdown" --> "true3dgameplay"
//
// -ACB- 1998/07/30 Took an axe to the item respawn code: now uses a
//                  double-linked list to store to individual items;
//                  limit removed; P_MobjItemRespawn replaces P_RespawnSpecials
//                  as the procedure that handles respawning of items.
//
//                  P_NightmareRespawnOld -> P_TeleportRespawn
//                  P_NightmareRespawnNew -> P_ResurrectRespawn
//
// -ACB- 1998/07/31 Use new procedure to handle flying missiles that hammer
//                  into sky-hack walls & ceilings. Also don't explode the
//                  missile if it hits sky-hack ceiling or floor.
//
// -ACB- 1998/08/06 Implemented limitless mobjdef list, altered/removed all
//                  mobjdef[] references.
//
// -AJA- 1999/07/21: Replaced some non-critical P_Randoms with M_Random.
//
// -AJA- 1999/07/30: Removed redundant code from P_SpawnMobj (it was
//                   virtually identical to P_MobjCreateObject).
//
// -AJA- 1999/09/15: Removed P_SpawnMobj itself :-).

const LADDER_FRICTION: f32 = 0.5;

// From cpp/src/p_mobj.h, p_local.h and p_spec.h

const STOPSPEED: f32 = 0.07;
const OOF_SPEED: f32 = 20.0;
const MAXMOVE: f32 = 200.0;
const STEPMOVE: f32 = 16.0;
const RESPAWN_DELAY: c_int = TICRATE / 2;
const MENU_GRAV_NORMAL: c_int = 8;

/// From cpp/ddf/types.h
const ANG1: c_int = 0x00B6_0B61;

/// The links of an object which is not in the list any more.
const NOT_IN_LIST: *mut mobj_t = ptr::without_provenance_mut(usize::MAX);

/// Item-in-Respawn-que Structure -ACB- 1998/07/30
#[repr(C)]
pub struct iteminque_t {
    pub spawnpoint: spawnpoint_t,
    pub time: c_int,
    pub next: *mut iteminque_t,
    pub prev: *mut iteminque_t,
}

layout!(iteminque_t: 64 {
    spawnpoint: 0,
    time: 40,
    next: 48,
    prev: 56,
});

/// List of all objects in map.
#[unsafe(no_mangle)]
pub static mut mobjlisthead: *mut mobj_t = ptr::null_mut();

#[unsafe(no_mangle)]
pub static mut itemquehead: *mut iteminque_t = ptr::null_mut();

thread_local! {
    /// Where objects go to die...  `remove_queue` in C++.
    static REMOVE_QUEUE: RefCell<Vec<*mut mobj_t>> = const { RefCell::new(Vec::new()) };
}

// C++ also had `P_DumpMobjs`, which wrote all objects to the log.  Nothing called it.

// All unsafe functions below have the same condition.  The public ones repeat it.
//
// # Safety
//
// The level must be loaded, and the objects must exist.

/// `isRemoved` in C++.
unsafe fn is_removed(mo: *const mobj_t) -> bool {
    // SAFETY: see above
    unsafe { (*mo).state.is_null() }
}

/// The number of the next state.
unsafe fn next_state_number(mo: *const mobj_t) -> c_int {
    // SAFETY: see above
    unsafe {
        if (*mo).next_state.is_null() {
            S_NULL
        } else {
            (*mo).next_state.offset_from(states) as c_int
        }
    }
}

/// The name of an object, for messages.
unsafe fn object_name(mo: *const mobj_t) -> String {
    // SAFETY: see above
    unsafe {
        if (*mo).info.is_null() {
            return "???".to_string();
        }
        let name = (*(*mo).info).name.data;
        if name.is_null() {
            return String::new();
        }
        CStr::from_ptr(name).to_string_lossy().into_owned()
    }
}

/// Does the player of this object use a jetpack?
unsafe fn has_jetpack(mo: *const mobj_t) -> bool {
    // SAFETY: see above
    unsafe { !(*mo).player.is_null() && (*(*mo).player).powers[PW_Jetpack as usize] > 0.0 }
}

/// convenience function
/// -AJA- FIXME: duplicate code from p_map.c
unsafe fn PointOnLineSide(x: f32, y: f32, ld: *const line_t) -> c_int {
    // SAFETY: see above
    unsafe {
        let div = divline_t {
            x: (*(*ld).v1).x,
            y: (*(*ld).v1).y,
            dx: (*ld).dx,
            dy: (*ld).dy,
        };

        P_PointOnDivlineSide(x, y, &div)
    }
}

/// -AJA- 1999/10/18: written.
unsafe fn EnterBounceStates(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        if (*(*mo).info).bounce_state == S_NULL {
            return;
        }

        // ignore if disarmed
        if (*mo).extendedflags & EF_JUSTBOUNCED != 0 {
            return;
        }

        // give deferred states a higher priority
        if (*mo).state.is_null()
            || (*mo).next_state.is_null()
            || next_state_number(mo) != (*(*mo).state).nextstate
        {
            return;
        }

        (*mo).extendedflags |= EF_JUSTBOUNCED;

        P_SetMobjState(mo, (*(*mo).info).bounce_state);
    }
}

/// -AJA- 1999/08/22: written.
unsafe fn BounceOffWall(mo: *mut mobj_t, wall: *mut line_t) {
    // SAFETY: see above
    unsafe {
        let mut angle = R_PointToAngle(0.0, 0.0, (*mo).mom.x, (*mo).mom.y);
        let wall_angle = R_PointToAngle(0.0, 0.0, (*wall).dx, (*wall).dy);

        let mut diff = wall_angle.wrapping_sub(angle);

        if diff > ANG90 && diff < ANG270 {
            diff = diff.wrapping_sub(ANG180);
        }

        // -AJA- Prevent getting stuck at some walls...

        let radius = (*(*mo).info).radius;
        let dest_x = (*mo).x + M_Cos(angle) * ((*mo).speed + radius) * 4.0;
        let dest_y = (*mo).y + M_Sin(angle) * ((*mo).speed + radius) * 4.0;

        if PointOnLineSide((*mo).x, (*mo).y, wall) == PointOnLineSide(dest_x, dest_y, wall) {
            // Result is the same, thus we haven't crossed the line.  Choose a
            // random angle to bounce away.  And don't attenuate the speed (so
            // we can get far enough away).

            angle = (P_Random() as angle_t) << (angle_t::BITS - 8);
        } else {
            angle = angle.wrapping_add(diff << 1);
        }

        // calculate new momentum

        (*mo).speed *= (*(*mo).info).bounce_speed;

        (*mo).mom.x = M_Cos(angle) * (*mo).speed;
        (*mo).mom.y = M_Sin(angle) * (*mo).speed;
        (*mo).angle = angle;

        EnterBounceStates(mo);
    }
}

/// -AJA- 1999/10/18: written.
unsafe fn BounceOffPlane(mo: *mut mobj_t, dir: f32) {
    // SAFETY: see above
    unsafe {
        // calculate new momentum

        (*mo).speed *= (*(*mo).info).bounce_speed;

        (*mo).mom.x = M_Cos((*mo).angle) * (*mo).speed;
        (*mo).mom.y = M_Sin((*mo).angle) * (*mo).speed;
        (*mo).mom.z = dir * (*mo).speed * (*(*mo).info).bounce_up;

        EnterBounceStates(mo);
    }
}

/// -AJA- 1999/09/25: written.
unsafe fn CorpseShouldSlide(mo: *mut mobj_t) -> bool {
    let is_small = |mom: f32| -0.25 < mom && mom < 0.25;

    // SAFETY: see above
    unsafe {
        if is_small((*mo).mom.x) && is_small((*mo).mom.y) {
            return false;
        }

        let mut floor = 0.0;
        let mut ceil = 0.0;
        P_ComputeThingGap(
            mo,
            (*(*mo).subsector).sector,
            (*mo).z,
            &raw mut floor,
            &raw mut ceil,
        );

        (*mo).floorz != floor
    }
}

/// Gives the object the size and solidity of this definition, if it then fits in this
/// place.  The same code is in `TeleportRespawn` and `ResurrectRespawn` in C++.
///
/// -ACB- 2004/02/01 Check if the object can respawn in this position with
/// its correct radius. Should this check fail restore the old values back
unsafe fn restore_size(mobj: *mut mobj_t, info: *const mobjtype_c, x: f32, y: f32, z: f32) -> bool {
    // SAFETY: see above
    unsafe {
        let oldradius = (*mobj).radius;
        let oldheight = (*mobj).height;
        let oldflags = (*mobj).flags;

        (*mobj).radius = (*info).radius;
        (*mobj).height = (*info).height;

        // Should it be solid?
        if (*info).flags & MF_SOLID != 0 {
            (*mobj).flags |= MF_SOLID;
        }

        if P_CheckAbsPosition(mobj, x, y, z) {
            return true;
        }

        (*mobj).radius = oldradius;
        (*mobj).height = oldheight;
        (*mobj).flags = oldflags;
        false
    }
}

unsafe fn TeleportRespawn(mobj: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let info = (*mobj).spawnpoint.info;

        if info.is_null() {
            return;
        }

        let x = (*mobj).spawnpoint.x;
        let y = (*mobj).spawnpoint.y;
        let z = (*mobj).spawnpoint.z;

        // something is occupying it's position?
        if !restore_size(mobj, info, x, y, z) {
            return;
        }

        // spawn a teleport fog at old spot
        // because of removal of the body...

        // temp fix for teleport flash...
        if !(*info).respawneffect.is_null() {
            P_MobjCreateObject((*mobj).x, (*mobj).y, (*mobj).z, (*info).respawneffect);
        }

        // spawn a teleport fog at the new spot...

        // temp fix for teleport flash...
        if !(*info).respawneffect.is_null() {
            P_MobjCreateObject(x, y, z, (*info).respawneffect);
        }

        // spawn it, inheriting attributes from deceased one
        // -ACB- 1998/08/06 Create Object
        let new_mo = P_MobjCreateObject(x, y, z, info);

        (*new_mo).spawnpoint = (*mobj).spawnpoint;
        (*new_mo).angle = (*mobj).spawnpoint.angle;
        (*new_mo).vertangle = (*mobj).spawnpoint.vertangle;
        (*new_mo).tag = (*mobj).spawnpoint.tag;

        if (*mobj).spawnpoint.flags & MF_AMBUSH != 0 {
            (*new_mo).flags |= MF_AMBUSH;
        }

        (*new_mo).reactiontime = RESPAWN_DELAY;

        // remove the old monster.
        P_RemoveMobj(mobj);
    }
}

/// -ACB- 1998/07/29 Prevented respawning of ghosts
///                  Make monster deaf, if originally deaf
///                  Given a reaction time, delays monster starting up immediately.
///                  Doesn't try to raise an object with no raisestate
unsafe fn ResurrectRespawn(mobj: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let info = (*mobj).info;

        // cannot raise the unraisable
        if (*info).raise_state == S_NULL {
            return;
        }

        // don't respawn gibs
        if (*mobj).extendedflags & EF_GIBBED != 0 {
            return;
        }

        if !restore_size(mobj, info, (*mobj).x, (*mobj).y, (*mobj).z) {
            return;
        }

        // Resurrect monster
        if !(*info).overkill_sound.is_null() {
            S_StartFX(
                (*info).overkill_sound,
                P_MobjGetSfxCategory(mobj),
                mobj.cast(),
                0,
            );
        }

        P_SetMobjState(mobj, (*info).raise_state);

        SYS_ASSERT!(!is_removed(mobj));

        (*mobj).flags = (*info).flags;
        (*mobj).extendedflags = (*info).extendedflags;
        (*mobj).hyperflags = (*info).hyperflags;
        (*mobj).health = (*info).spawnhealth;

        (*mobj).visibility = (*info).translucency;
        (*mobj).movecount = 0; // -ACB- 1998/08/03 Don't head off in any direction

        mobj_t::SetSource(mobj, ptr::null_mut());
        mobj_t::SetTarget(mobj, ptr::null_mut());

        (*mobj).tag = (*mobj).spawnpoint.tag;

        if (*mobj).spawnpoint.flags & MF_AMBUSH != 0 {
            (*mobj).flags |= MF_AMBUSH;
        }

        (*mobj).reactiontime = RESPAWN_DELAY;
    }
}

/// `mobj_t::ClearStaleRefs` in C++.
unsafe fn ClearStaleRefs(mo: *mut mobj_t) {
    let is_stale = |other: *mut mobj_t| {
        // SAFETY: see above
        !other.is_null() && unsafe { is_removed(other) }
    };

    // SAFETY: see above
    unsafe {
        if is_stale((*mo).target) {
            mobj_t::SetTarget(mo, ptr::null_mut());
        }
        if is_stale((*mo).source) {
            mobj_t::SetSource(mo, ptr::null_mut());
        }
        if is_stale((*mo).tracer) {
            mobj_t::SetTracer(mo, ptr::null_mut());
        }

        if is_stale((*mo).supportobj) {
            mobj_t::SetSupportObj(mo, ptr::null_mut());
        }
        if is_stale((*mo).above_mo) {
            mobj_t::SetAboveMo(mo, ptr::null_mut());
        }
        if is_stale((*mo).below_mo) {
            mobj_t::SetBelowMo(mo, ptr::null_mut());
        }
    }
}

/// Finally destroy the map object.
unsafe fn DeleteMobj(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Sound might still be playing, so use remove the
        // link between object and effect

        S_StopFX(mo.cast());

        if (*mo).refcount != 0 {
            I_Error(&format!(
                "INTERNAL ERROR: Reference count {}",
                (*mo).refcount
            ));
        }

        bridge_delete_mobj(mo);
    }
}

/// Returns true if the mobj is still present.
///
/// # Safety
///
/// The object must exist, in a loaded level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SetMobjState(mobj: *mut mobj_t, state: c_int) -> bool {
    // SAFETY: see above
    unsafe {
        // ignore removed objects
        if is_removed(mobj) {
            return false;
        }

        if state == S_NULL {
            P_RemoveMobj(mobj);
            return false;
        }

        let st = states.add(state as usize);

        // model interpolation stuff
        let old = (*mobj).state;
        let is_model = |state: *const state_t| c_int::from((*state).flags) & SFF_Model != 0;

        (*mobj).model_last_frame =
            if is_model(st) && is_model(old) && (*st).sprite == (*old).sprite && (*st).tics > 1 {
                c_int::from((*old).frame)
            } else {
                -1
            };

        (*mobj).state = st;
        (*mobj).tics = (*st).tics;
        (*mobj).next_state = if (*st).nextstate == S_NULL {
            ptr::null()
        } else {
            states.add((*st).nextstate as usize)
        };

        if let Some(action) = (*st).action {
            action(mobj);
        }

        true
    }
}

/// -AJA- 2010/07/10: mundo hack for DDF inheritance. When jumping
///                   to an old state, check if a newer one exists.
unsafe fn P_SetMobjState2(mobj: *mut mobj_t, state: c_int) -> bool {
    // SAFETY: see above
    unsafe {
        if is_removed(mobj) {
            return false;
        }

        // state is old?
        let state = if state == S_NULL {
            S_NULL
        } else {
            bridge_thing_state((*mobj).info, state)
        };

        P_SetMobjState(mobj, state)
    }
}

/// Similiar to P_SetMobjState, but no actions are performed yet.
/// The new state will entered when the P_MobjThinker code reaches it,
/// which may happen in the current tick, or at worst the next tick.
///
/// Prevents re-entrancy into code like P_CheckRelPosition which is
/// inherently non re-entrant.
///
/// -AJA- 1999/09/12: written.
///
/// # Safety
///
/// The object must exist, in a loaded level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SetMobjStateDeferred(
    mo: *mut mobj_t,
    stnum: c_int,
    tic_skip: c_int,
) -> bool {
    // SAFETY: see above
    unsafe {
        // ignore removed objects
        if is_removed(mo) || (*mo).next_state.is_null() {
            return false;
        }

        (*mo).next_state = if stnum == S_NULL {
            ptr::null()
        } else {
            states.add(stnum as usize)
        };

        (*mo).tics = 0;
        (*mo).tic_skip = tic_skip;

        true
    }
}

/// Look for the given label in the mobj's states.  Returns the state
/// number if found, otherwise S_NULL.
///
/// # Safety
///
/// The object must exist, and the label must end with a 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_MobjFindLabel(mobj: *mut mobj_t, label: *const c_char) -> c_int {
    // SAFETY: see above
    unsafe { bridge_thing_find_label((*mobj).info, label) }
}

/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SetMobjDirAndSpeed(
    mo: *mut mobj_t,
    angle: angle_t,
    slope: f32,
    speed: f32,
) {
    // SAFETY: see above
    unsafe {
        (*mo).angle = angle;
        (*mo).vertangle = M_ATan(slope);

        (*mo).mom.z = M_Sin((*mo).vertangle) * speed;
        let speed = speed * M_Cos((*mo).vertangle);

        (*mo).mom.x = M_Cos(angle) * speed;
        (*mo).mom.y = M_Sin(angle) * speed;
    }
}

const NO_MOMENTUM: vec3_t = vec3_t {
    x: 0.0,
    y: 0.0,
    z: 0.0,
};

/// -AJA- 1999/09/12: Now uses P_SetMobjStateDeferred, since this
///       routine can be called by TryMove/PIT_CheckRelThing.
///
/// # Safety
///
/// The object must exist, in a loaded level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_MobjExplodeMissile(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*mo).mom = NO_MOMENTUM;

        (*mo).flags &= !(MF_MISSILE | MF_TOUCHY);
        (*mo).extendedflags &= !(EF_BOUNCE | EF_USABLE);

        let info = (*mo).info;

        if !(*info).deathsound.is_null() {
            S_StartFX((*info).deathsound, SNCAT_Object, mo.cast(), 0);
        }

        // mobjdef used -ACB- 1998/08/06
        P_SetMobjStateDeferred(mo, (*info).death_state, P_Random() & 3);
    }
}

unsafe fn AddRegionProperties(
    mo: *const mobj_t,
    bz: f32,
    tz: f32,
    new_p: &mut region_properties_t,
    f_h: f32,
    c_h: f32,
    p: *const region_properties_t,
) {
    // SAFETY: see above
    unsafe {
        let flags = special_flags(p);

        let mut factor: f32 = 1.0;

        SYS_ASSERT!(tz > bz);

        if tz > c_h {
            factor -= factor * (tz - c_h) / (tz - bz);
        }

        if bz < f_h {
            factor -= factor * (f_h - bz) / (tz - bz);
        }

        if factor <= 0.0 {
            return;
        }

        new_p.gravity += factor * (*p).gravity;
        new_p.viscosity += factor * (*p).viscosity;
        new_p.drag += factor * (*p).drag;

        // handle push sectors

        if flags & SECSP_WholeRegion == 0 && bz > f_h + 1.0 {
            return;
        }

        let mut push_mul: f32 = 1.0;

        if flags & SECSP_PushConstant == 0 {
            SYS_ASSERT!((*(*mo).info).mass > 0.0);
            push_mul = 100.0 / (*(*mo).info).mass;
        }

        if flags & SECSP_Proportional != 0 {
            push_mul *= factor;
        }

        new_p.push.x += push_mul * (*p).push.x;
        new_p.push.y += push_mul * (*p).push.y;
        new_p.push.z += push_mul * (*p).push.z;
    }
}

/// The flags of the sector type of these properties.
unsafe fn special_flags(p: *const region_properties_t) -> c_int {
    // SAFETY: see above
    unsafe {
        if (*p).special.is_null() {
            SECSP_PushConstant
        } else {
            (*(*p).special).special_flags
        }
    }
}

/// Calculates the properties (gravity etc..) acting on an object,
/// especially when the object is in multiple extrafloors with
/// different props.
///
/// Only used for players for now (too expensive to be used by
/// everything).
unsafe fn P_CalcFullProperties(mo: *const mobj_t) -> region_properties_t {
    // SAFETY: see above
    unsafe {
        let sector = (*(*mo).subsector).sector;

        let bz = (*mo).z;
        let tz = bz + (*mo).height;

        let mut new_p = region_properties_t {
            // C++ leaves these two out
            lightlevel: 0,
            colourmap: ptr::null(),

            r#type: 0, // these shouldn't be used
            special: ptr::null(),

            gravity: 0.0,
            // Note: friction not averaged: comes from region foot is in
            friction: (*(*sector).p).friction,
            viscosity: 0.0,
            drag: 0.0,
            push: NO_MOMENTUM,
        };

        let mut floor_h = (*sector).f_h;

        let mut S = (*sector).bottom_ef;
        let mut L = (*sector).bottom_liq;

        while !S.is_null() || !L.is_null() {
            let C;

            if L.is_null() || (!S.is_null() && (*S).bottom_h < (*L).bottom_h) {
                C = S;
                S = (*S).higher;
            } else {
                C = L;
                L = (*L).higher;
            }

            // ignore "hidden" liquids
            if (*C).bottom_h < floor_h || (*C).bottom_h > (*sector).c_h {
                continue;
            }

            if bz < (*C).bottom_h {
                new_p.friction = (*(*C).p).friction;
            }

            AddRegionProperties(mo, bz, tz, &mut new_p, floor_h, (*C).top_h, (*C).p);

            floor_h = (*C).top_h;
        }

        AddRegionProperties(mo, bz, tz, &mut new_p, floor_h, (*sector).c_h, (*sector).p);

        new_p
    }
}

/// Below FLT_MIN, rounding can cancel out the friction.  The momentum would
/// then get stuck just above zero, and the object would never stop.
/// The sign is kept, as when the CPU flushes such numbers to zero.
fn flush_to_zero(mom: f32) -> f32 {
    if mom.abs() < f32::MIN_POSITIVE {
        0.0_f32.copysign(mom)
    } else {
        mom
    }
}

/// The steps in which `P_XYMovement` moves an object by (xmove, ymove).
///
/// -ES- 1999/10/16 For fast mobjs, break down
///  the move into steps of max half radius for collision purposes.
fn movement_steps(radius: f32, xmove: &mut f32, ymove: &mut f32) -> (f32, f32) {
    // Use half radius as max step, if not exceptionally small.
    let maxstep = if radius > STEPMOVE {
        radius / 2.0
    } else {
        STEPMOVE / 2.0
    };

    // precalculate these two, they are used frequently
    let absx = xmove.abs();
    let absy = ymove.abs();

    if !(absx > maxstep || absy > maxstep) {
        // Step is less than half radius, so one iteration is enough.
        return (*xmove, *ymove);
    }

    // Do it in the most number of steps.
    if absx > absy {
        let xstep = if *xmove > 0.0 { maxstep } else { -maxstep };

        // almost orthogonal movements are rounded to orthogonal, to prevent
        // an infinite loop in some extreme cases.
        if absy * 256.0 < absx {
            *ymove = 0.0;
            (xstep, 0.0)
        } else {
            (xstep, *ymove * xstep / *xmove)
        }
    } else {
        let ystep = if *ymove > 0.0 { maxstep } else { -maxstep };

        if absx * 256.0 < absy {
            *xmove = 0.0;
            (0.0, ystep)
        } else {
            (*xmove * ystep / *ymove, ystep)
        }
    }
}

unsafe fn P_XYMovement(mo: *mut mobj_t, props: *const region_properties_t) {
    // SAFETY: see above
    unsafe {
        let orig_x = (*mo).x;
        let orig_y = (*mo).y;

        if (*mo).mom.x.abs() > MAXMOVE {
            let factor = MAXMOVE / (*mo).mom.x.abs();
            (*mo).mom.x *= factor;
            (*mo).mom.y *= factor;
        }

        if (*mo).mom.y.abs() > MAXMOVE {
            let factor = MAXMOVE / (*mo).mom.y.abs();
            (*mo).mom.x *= factor;
            (*mo).mom.y *= factor;
        }

        let mut xmove = (*mo).mom.x;
        let mut ymove = (*mo).mom.y;

        // -AJA- 1999/07/31: Ride that rawhide :->
        let above = (*mo).above_mo;
        if !above.is_null()
            && (*above).flags & MF_FLOAT == 0
            && (*above).floorz < (*mo).z + (*mo).height + 1.0
        {
            (*above).mom.x += xmove * (*(*mo).info).ride_friction;
            (*above).mom.y += ymove * (*(*mo).info).ride_friction;
        }

        // -AJA- 1999/10/09: Reworked viscosity.
        xmove *= 1.0 - (*props).viscosity;
        ymove *= 1.0 - (*props).viscosity;

        let (xstep, ystep) = movement_steps((*mo).radius, &mut xmove, &mut ymove);

        // Keep attempting moves until object has lost all momentum.
        loop {
            // if movement is more than half that of the maximum, attempt the move
            // in two halves or move.
            let ptryx;
            if xmove.abs() > xstep.abs() {
                ptryx = (*mo).x + xstep;
                xmove -= xstep;
            } else {
                ptryx = (*mo).x + xmove;
                xmove = 0.0;
            }

            let ptryy;
            if ymove.abs() > ystep.abs() {
                ptryy = (*mo).y + ystep;
                ymove -= ystep;
            } else {
                ptryy = (*mo).y + ymove;
                ymove = 0.0;
            }

            // unable to complete desired move ?
            if !P_TryMove(mo, ptryx, ptryy) {
                shoot_passed_lines(mo);
                jump_out_of_water(mo);

                if (*(*mo).info).flags & MF_SLIDE != 0 {
                    P_SlideMove(mo, ptryx, ptryy);
                } else if (*mo).extendedflags & EF_BOUNCE != 0 {
                    // -KM- 1999/01/31 Bouncy objects (grenades)
                    // -AJA- 1999/07/30: Moved up here.

                    if blockline.is_null() {
                        remove_or_explode(mo, mobj_hit_sky);
                        return;
                    }

                    BounceOffWall(mo, blockline);
                    xmove = 0.0;
                    ymove = 0.0;
                } else if (*mo).flags & MF_MISSILE != 0 {
                    remove_or_explode(mo, mobj_hit_sky);
                    return;
                } else {
                    xmove = 0.0;
                    ymove = 0.0;
                    (*mo).mom.x = 0.0;
                    (*mo).mom.y = 0.0;
                }
            }

            if xmove == 0.0 && ymove == 0.0 {
                break;
            }
        }

        if (*mo).extendedflags & EF_NOFRICTION != 0 || (*mo).flags & MF_SKULLFLY != 0 {
            return;
        }

        // do not stop sliding if halfway off a step with some momentum
        if (*mo).flags & MF_CORPSE != 0 && CorpseShouldSlide(mo) {
            return;
        }

        //
        // -MH- 1998/08/18 - make mid-air movement normal when using the jetpack
        //      When in mid-air there's no friction so you slide about
        //      uncontrollably. This is realistic but makes the game
        //      difficult to control to the extent that for normal people,
        //      it's not worth playing - a bit like having auto-aim
        //      permanently off (as most real people are not crack-shots!)
        //
        let slowdown = if (*mo).z > (*mo).floorz && (*mo).on_ladder < 0 && !has_jetpack(mo) {
            // apply drag when airborne
            (*props).drag
        } else {
            (*props).friction
        };

        (*mo).mom.x = flush_to_zero((*mo).mom.x * slowdown);
        (*mo).mom.y = flush_to_zero((*mo).mom.y * slowdown);

        let player = (*mo).player;
        if !player.is_null() {
            let x_diff = (orig_x - (*mo).x).abs();
            let y_diff = (orig_y - (*mo).y).abs();

            // `APPROX_DIST2` in cpp/src/r_gldefs.h
            let speed = x_diff + y_diff - 0.5 * x_diff.min(y_diff);

            (*player).actual_speed =
                (f64::from((*player).actual_speed) * 0.8 + f64::from(speed) * 0.2) as f32;

            if (*mo).mom.x.abs() < STOPSPEED
                && (*mo).mom.y.abs() < STOPSPEED
                && (*player).cmd.forwardmove == 0
                && (*player).cmd.sidemove == 0
            {
                (*mo).mom.x = 0.0;
                (*mo).mom.y = 0.0;
            }
        }
    }
}

/// check for missiles hitting shootable lines
/// NOTE: this is for solid lines.  The "pass over" case is
/// handled in P_TryMove().
///
/// A part of `P_XYMovement` in C++, like the next function.
unsafe fn shoot_passed_lines(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        if (*mo).flags & MF_MISSILE == 0
            || !((*mo).currentattack.is_null()
                || (*(*mo).currentattack).flags & AF_NoTriggerLines == 0)
        {
            return;
        }

        //
        // -AJA- Seems this is called to handle this situation:
        // P_TryMove is called, but fails because missile would hit
        // solid line.  BUT missile did pass over some special lines.
        // These special lines were not activated in P_TryMove since it
        // failed.  Ugh !
        //
        for_each_spechit(|ld| {
            P_ShootSpecialLine(ld, PointOnLineSide((*mo).x, (*mo).y, ld), (*mo).source);
        });

        if !blockline.is_null() && !(*blockline).special.is_null() {
            let side = PointOnLineSide((*mo).x, (*mo).y, blockline);
            P_ShootSpecialLine(blockline, side, (*mo).source);
        }
    }
}

/// -AJA- 2008/01/20: Jumping out of Water
unsafe fn jump_out_of_water(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let player = (*mo).player;

        if !blockline.is_null()
            && !(*blockline).backsector.is_null()
            && !player.is_null()
            && (*player).mo == mo
            && (*player).wet_feet
            && !(*player).swimming
            && (*player).jumpwait == 0
            && (*mo).z > (*mo).floorz + 0.5
        {
            let i = P_FindThingGap(
                (*blockline).gaps,
                c_int::from((*blockline).gap_num),
                (*mo).z + (*mo).height,
                (*mo).z + 2.0 * (*mo).height,
            );

            let ground_h = if i >= 0 {
                (*(*blockline).gaps.add(i as usize)).f
            } else {
                (*(*blockline).frontsector)
                    .f_h
                    .max((*(*blockline).backsector).f_h)
            };

            if (*mo).z < ground_h - 20.5
                && f64::from((*mo).z) > f64::from(ground_h) - f64::from((*mo).height) * 1.4
            {
                P_PlayerJump(player, 60.0, 2 * TICRATE);
            }
        }
    }
}

/// A missile hits something.  It disappears in the sky, and explodes otherwise.
unsafe fn remove_or_explode(mo: *mut mobj_t, sky: bool) {
    // SAFETY: see above
    unsafe {
        if sky {
            P_MobjRemoveMissile(mo); // New Procedure -ACB- 1998/07/30
        } else {
            P_MobjExplodeMissile(mo);
        }
    }
}

/// Ends the fall on the floor, or on the ceiling if gravity is negative.  C++ has
/// this twice in `P_ZMovement`.  `zmove` and `momz` are the speed towards it.
unsafe fn hit_plane(mo: *mut mobj_t, gravity: f32, zmove: f32, momz: f32, is_floor: bool) {
    // SAFETY: see above
    unsafe {
        let player = (*mo).player;
        let info = (*mo).info;

        let hurt_momz = gravity * (*info).maxfall;
        let fly_or_swim =
            !player.is_null() && ((*player).swimming || has_jetpack(mo) || (*mo).on_ladder >= 0);
        let falls = if is_floor {
            gravity > 0.0
        } else {
            gravity < 0.0
        };

        if !player.is_null() && falls && zmove > OOF_SPEED && !fly_or_swim {
            // Squat down. Decrease viewheight for a moment after hitting the
            // ground (hard), and utter appropriate sound.
            (*player).deltaviewheight = (if is_floor { -zmove } else { zmove }) / 8.0;
            S_StartFX((*info).oof_sound, P_MobjGetSfxCategory(mo), mo.cast(), 0);
        }
        // -KM- 1998/12/16 If bigger than max fall, take damage.
        if (*info).maxfall > 0.0 && falls && momz > hurt_momz && (player.is_null() || !fly_or_swim)
        {
            P_DamageMobj(
                mo,
                ptr::null_mut(),
                ptr::null_mut(),
                momz - hurt_momz,
                ptr::null(),
                false,
            );
        }

        // -KM- 1999/01/31 Bouncy bouncy...
        // On the ceiling:
        // -KM- 1999/01/31 More bouncing.
        if (*mo).extendedflags & EF_BOUNCE != 0 {
            BounceOffPlane(mo, if is_floor { 1.0 } else { -1.0 });

            // don't bounce forever on the floor
            if (*mo).flags & MF_NOGRAVITY == 0 && (*mo).mom.z.abs() < STOPSPEED + gravity.abs() {
                (*mo).mom = NO_MOMENTUM;
            }
        } else {
            (*mo).mom.z = 0.0;
        }
    }
}

/// Does the missile, which touches this object, continue?
unsafe fn passes_object(mo: *mut mobj_t, other: *mut mobj_t) -> bool {
    // SAFETY: see above
    unsafe {
        (*other).flags & MF_SHOOTABLE != 0
            && (*mo).source != other
            && (P_MissileContact(mo, other) < 0 || (*mo).extendedflags & EF_TUNNEL != 0)
    }
}

/// A missile hits the floor or the ceiling.
unsafe fn missile_hits_plane(mo: *mut mobj_t, sky: bool) {
    // SAFETY: see above
    unsafe {
        // if the floor is sky, don't explode missile -ACB- 1998/07/31
        if sky || (*mo).extendedflags & EF_BOUNCE == 0 {
            remove_or_explode(mo, sky);
        }
    }
}

/// Does gravity not apply to this object?
///
/// -MH- 1998/08/18 - Disable gravity while player has jetpack
///                   (nearly forgot this one:-)
unsafe fn is_weightless(mo: *const mobj_t) -> bool {
    // SAFETY: see above
    unsafe { (*mo).flags & MF_NOGRAVITY != 0 || has_jetpack(mo) || (*mo).on_ladder >= 0 }
}

unsafe fn P_ZMovement(mo: *mut mobj_t, props: *const region_properties_t) {
    // SAFETY: see above
    unsafe {
        let player = (*mo).player;
        let info = (*mo).info;

        // -KM- 1998/11/25 Gravity is now not precalculated so that
        //  menu changes affect instantly.
        let gravity =
            (*props).gravity / 8.0 * level_flags.menu_grav as f32 / MENU_GRAV_NORMAL as f32;

        // check for smooth step up
        if !player.is_null() && (*player).mo == mo && (*mo).z < (*mo).floorz {
            (*player).viewheight -= (*mo).floorz - (*mo).z;
            (*player).viewz -= (*mo).floorz - (*mo).z;
            (*player).deltaviewheight = ((*player).std_viewheight - (*player).viewheight) / 8.0;
        }

        let zmove = (*mo).mom.z * (1.0 - (*props).viscosity);

        // adjust height
        (*mo).z += zmove;

        let target = (*mo).target;
        if (*mo).flags & MF_FLOAT != 0
            && !target.is_null()
            && (*mo).flags & MF_SKULLFLY == 0
            && (*mo).flags & MF_INFLOAT == 0
        {
            // float down towards target if too close
            let dist = P_ApproxDistance_2D((*mo).x - (*target).x, (*mo).y - (*target).y);
            let delta = (*target).z + ((*mo).height / 2.0) - (*mo).z;

            if delta < 0.0 && dist < -(delta * 3.0) {
                (*mo).z -= (*info).float_speed;
            } else if delta > 0.0 && dist < delta * 3.0 {
                (*mo).z += (*info).float_speed;
            }
        }

        //
        //  HIT FLOOR ?
        //

        if (*mo).z <= (*mo).floorz {
            if (*mo).flags & MF_SKULLFLY != 0 {
                (*mo).mom.z = -(*mo).mom.z;
            }

            if (*mo).mom.z < 0.0 {
                hit_plane(mo, gravity, -zmove, -(*mo).mom.z, true);
            }

            (*mo).z = (*mo).floorz;

            if (*mo).flags & MF_MISSILE != 0 && (*mo).flags & MF_NOCLIP == 0 {
                // -AJA- 2003/10/09: handle missiles that hit a monster on
                //       the head from a sharp downward angle (such a case
                //       is missed by PIT_CheckRelThing).  FIXME: more kludge.

                let below = (*mo).below_mo;
                if !below.is_null()
                    && (*mo).floorz as c_int == ((*below).z + (*(*below).info).height) as c_int
                    && passes_object(mo, below)
                {
                    return;
                }

                let sector = (*(*mo).subsector).sector;
                let sky = IS_SKY(&raw const (*sector).floor) && (*sector).f_h >= (*mo).floorz;

                missile_hits_plane(mo, sky);
                return;
            }
        } else if gravity > 0.0 && !is_weightless(mo) {
            // thing is above the ground, therefore apply gravity
            (*mo).mom.z -= gravity;
        }

        //
        //  HIT CEILING ?
        //

        if (*mo).z + (*mo).height > (*mo).ceilingz {
            if (*mo).flags & MF_SKULLFLY != 0 {
                (*mo).mom.z = -(*mo).mom.z; // the skull slammed into something
            }

            // hit the ceiling
            if (*mo).mom.z > 0.0 {
                hit_plane(mo, gravity, zmove, (*mo).mom.z, false);
            }

            (*mo).z = (*mo).ceilingz - (*mo).height;

            if (*mo).flags & MF_MISSILE != 0 && (*mo).flags & MF_NOCLIP == 0 {
                let above = (*mo).above_mo;
                if !above.is_null()
                    && (*mo).ceilingz as c_int == (*above).z as c_int
                    && passes_object(mo, above)
                {
                    return;
                }

                let sector = (*(*mo).subsector).sector;
                let sky = IS_SKY(&raw const (*sector).ceil) && (*sector).c_h <= (*mo).ceilingz;

                missile_hits_plane(mo, sky);
                return;
            }
        } else if gravity < 0.0 && !is_weightless(mo) {
            // thing is below ceiling, therefore apply any negative gravity
            (*mo).mom.z += -gravity;
        }

        // update the object's vertical region
        P_TryMove(mo, (*mo).x, (*mo).y);

        // apply drag -- but not to frictionless things
        if (*mo).extendedflags & EF_NOFRICTION != 0 || (*mo).flags & MF_SKULLFLY != 0 {
            return;
        }

        // ladders have friction
        (*mo).mom.z *= if (*mo).on_ladder >= 0 {
            LADDER_FRICTION
        } else if has_jetpack(mo) {
            (*props).friction
        } else {
            (*props).drag
        };

        // avoid getting stuck just above zero, see P_XYMovement
        (*mo).mom.z = flush_to_zero((*mo).mom.z);

        let player = (*mo).player;
        if !player.is_null() && (*mo).mom.z.abs() < STOPSPEED && (*player).cmd.upwardmove == 0 {
            (*mo).mom.z = 0.0;
        }
    }
}

const MAX_THINK_LOOP: c_int = 8;

unsafe fn P_MobjThinker(mobj: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        if (*mobj).next == NOT_IN_LIST {
            I_Error("P_MobjThinker INTERNAL ERROR: mobj has been Z_Freed");
        }

        SYS_ASSERT!(!(*mobj).state.is_null());
        SYS_ASSERT!((*mobj).refcount >= 0);

        ClearStaleRefs(mobj);

        (*mobj).visibility = (15.0 * (*mobj).visibility + (*mobj).vis_target) / 16.0;
        (*mobj).dlight.r = (15.0 * (*mobj).dlight.r + (*mobj).dlight.target) / 16.0;

        // position interpolation
        if (*mobj).lerp_num > 1 {
            (*mobj).lerp_pos += 1;

            if (*mobj).lerp_pos >= (*mobj).lerp_num {
                (*mobj).lerp_num = 0;
                (*mobj).lerp_pos = 0;
            }
        }

        // handle SKULLFLY attacks
        if (*mobj).flags & MF_SKULLFLY != 0 && (*mobj).mom.x == 0.0 && (*mobj).mom.y == 0.0 {
            // the skull slammed into something
            (*mobj).flags &= !MF_SKULLFLY;
            (*mobj).mom = NO_MOMENTUM;

            P_SetMobjState(mobj, (*(*mobj).info).idle_state);

            if is_removed(mobj) {
                return;
            }
        }

        // determine properties, & handle push sectors

        SYS_ASSERT!(!(*mobj).props.is_null());

        let player_props;
        let mut props: *const region_properties_t = (*mobj).props;

        if !(*mobj).player.is_null() {
            player_props = P_CalcFullProperties(mobj);
            props = &raw const player_props;

            (*mobj).mom.x += (*props).push.x;
            (*mobj).mom.y += (*props).push.y;
            (*mobj).mom.z += (*props).push.z;
        } else if (*props).push.x != 0.0 || (*props).push.y != 0.0 || (*props).push.z != 0.0 {
            let flags = special_flags(props);

            if !((*mobj).flags & MF_NOGRAVITY != 0 || flags & SECSP_PushAll != 0)
                && ((*mobj).z <= (*mobj).floorz + 1.0 || flags & SECSP_WholeRegion != 0)
            {
                let mut push_mul: f32 = 1.0;

                SYS_ASSERT!((*(*mobj).info).mass > 0.0);
                if flags & SECSP_PushConstant == 0 {
                    push_mul = 100.0 / (*(*mobj).info).mass;
                }

                (*mobj).mom.x += push_mul * (*props).push.x;
                (*mobj).mom.y += push_mul * (*props).push.y;
                (*mobj).mom.z += push_mul * (*props).push.z;
            }
        }

        // momentum movement
        if (*mobj).mom.x != 0.0 || (*mobj).mom.y != 0.0 || !(*mobj).player.is_null() {
            P_XYMovement(mobj, props);

            if is_removed(mobj) {
                return;
            }
        }

        if (*mobj).z != (*mobj).floorz || (*mobj).mom.z != 0.0 {
            P_ZMovement(mobj, props);

            if is_removed(mobj) {
                return;
            }
        }

        if (*mobj).fuse >= 0 {
            (*mobj).fuse -= 1;
            if (*mobj).fuse == 0 {
                P_MobjExplodeMissile(mobj);
            }

            if is_removed(mobj) {
                return;
            }
        }

        if (*mobj).tics < 0 {
            // check for nightmare respawn
            if (*mobj).extendedflags & EF_MONSTER == 0 {
                return;
            }

            // replaced respawnmonsters & newnmrespawn with respawnsetting
            // -ACB- 1998/07/30
            if !level_flags.respawn {
                return;
            }

            (*mobj).movecount += 1;

            //
            // Uses movecount as a timer, when movecount hits 12*TICRATE the
            // object will try to respawn. So after 12 seconds the object will
            // try to respawn.
            //
            if (*mobj).movecount < (*(*mobj).info).respawntime {
                return;
            }

            // if the first 5 bits of leveltime are on, don't respawn now...ok?
            if leveltime & 31 != 0 {
                return;
            }

            // give a limited "random" chance that respawn don't respawn now
            if P_Random() > 32 {
                return;
            }

            // replaced respawnmonsters & newnmrespawn with respawnsetting
            // -ACB- 1998/07/30
            if level_flags.res_respawn {
                ResurrectRespawn(mobj);
            } else {
                TeleportRespawn(mobj);
            }

            return;
        }

        // Cycle through states, calling action functions at transitions.
        // -AJA- 1999/09/12: reworked for deferred states.
        // -AJA- 2000/10/17: reworked again.

        for _loop_count in 0..MAX_THINK_LOOP {
            (*mobj).tics -= 1 + (*mobj).tic_skip;
            (*mobj).tic_skip = 0;

            if (*mobj).tics >= 1 {
                break;
            }

            // You can cycle through multiple states in a tic.
            // NOTE: returns false if object freed itself.

            P_SetMobjState2(mobj, next_state_number(mobj));

            if is_removed(mobj) {
                return;
            }

            if (*mobj).tics != 0 {
                break;
            }
        }
    }
}

/// Cycle through all mobjs and let them think.
///
/// # Safety
///
/// The level must be loaded.
pub unsafe fn P_RunMobjThinkers() {
    // SAFETY: see above
    unsafe {
        let mut mo = mobjlisthead;
        while !mo.is_null() {
            let next = (*mo).next;

            P_MobjThinker(mo);

            mo = next;
        }

        P_RemoveQueuedMobjs(false);
    }
}

/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ClearAllStaleRefs() {
    // SAFETY: see above
    unsafe {
        let mut mo = mobjlisthead;
        while !mo.is_null() {
            ClearStaleRefs(mo);
            mo = (*mo).next;
        }

        for pnum in 0..MAXPLAYERS {
            let p = players[pnum];

            if !p.is_null() && !(*p).attacker.is_null() && is_removed((*p).attacker) {
                (*p).attacker = ptr::null_mut();
            }
        }
    }
}

/// Removes all the mobjs in the remove_queue list.
///
/// -ES- 1999/10/24 Written.
///
/// # Safety
///
/// With `force_all`, nothing may use the removed objects any more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RemoveQueuedMobjs(force_all: bool) {
    // nothing adds an object while this runs
    let mut queue = REMOVE_QUEUE.take();

    queue.retain(|&mo| {
        // SAFETY: an object in this list exists until it is deleted here
        unsafe {
            (*mo).fuse -= 1;

            if !force_all && (*mo).fuse == 1 && (*mo).refcount != 0 {
                warn!(
                    "Bad ref count for {} = {}.",
                    object_name(mo),
                    (*mo).refcount
                );
            }

            if force_all || ((*mo).fuse <= 0 && (*mo).refcount == 0) {
                DeleteMobj(mo);
                return false;
            }
        }

        true
    });

    REMOVE_QUEUE.set(queue);
}

unsafe fn AddMobjToList(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*mo).prev = ptr::null_mut();
        (*mo).next = mobjlisthead;

        if !(*mo).next.is_null() {
            SYS_ASSERT!((*(*mo).next).prev.is_null());
            (*(*mo).next).prev = mo;
        }

        mobjlisthead = mo;
    }
}

unsafe fn RemoveMobjFromList(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        if !(*mo).prev.is_null() {
            SYS_ASSERT!((*(*mo).prev).next == mo);
            (*(*mo).prev).next = (*mo).next;
        } else {
            // no previous, must be first item
            SYS_ASSERT!(mobjlisthead == mo);
            mobjlisthead = (*mo).next;
        }

        if !(*mo).next.is_null() {
            SYS_ASSERT!((*(*mo).next).prev == mo);
            (*(*mo).next).prev = (*mo).prev;
        }

        (*mo).next = NOT_IN_LIST;
        (*mo).prev = NOT_IN_LIST;
    }
}

/// Removes the object from the play simulation: no longer thinks, if
/// the mobj is MF_SPECIAL: i.e. item can be picked up, it is added to
/// the item-respawn-que, so it gets respawned if needed; The respawning
/// only happens if itemrespawn is set or the deathmatch mode is
/// version 2.0: altdeath.
///
/// # Safety
///
/// The object must exist, in a loaded level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RemoveMobj(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        if is_removed(mo) {
            debug!("Warning: Object {mo:p} ({}) REMOVED TWICE", object_name(mo));
            return;
        }

        if (*(*mo).info).flags & MF_SPECIAL != 0
            && (*mo).flags & MF_MISSILE == 0
            && (deathmatch >= 2 || level_flags.itemrespawn)
            && (*mo).extendedflags & EF_NORESPAWN == 0
            && (*mo).flags & MF_DROPPED == 0
        {
            let newbie = bridge_new_iteminque();

            (*newbie).spawnpoint = (*mo).spawnpoint;
            (*newbie).time = (*(*mo).info).respawntime;
            (*newbie).next = ptr::null_mut();
            (*newbie).prev = ptr::null_mut();

            if itemquehead.is_null() {
                itemquehead = newbie;
            } else {
                let mut tail = itemquehead;
                while !(*tail).next.is_null() {
                    tail = (*tail).next;
                }

                (*newbie).prev = tail;

                (*tail).next = newbie;
            }
        }

        // mark as REMOVED
        (*mo).state = ptr::null();
        (*mo).next_state = ptr::null();

        // Clear all references to other mobjs
        mobj_t::SetTarget(mo, ptr::null_mut());
        mobj_t::SetSource(mo, ptr::null_mut());
        mobj_t::SetTracer(mo, ptr::null_mut());

        mobj_t::SetSupportObj(mo, ptr::null_mut());
        mobj_t::SetAboveMo(mo, ptr::null_mut());
        mobj_t::SetBelowMo(mo, ptr::null_mut());

        // unlink from sector and block lists
        P_UnsetThingFinally(mo);

        // remove from global list
        RemoveMobjFromList(mo);

        // set timer to keep in the remove queue ("IN LIMBO")
        (*mo).fuse = TICRATE * 3;

        REMOVE_QUEUE.with_borrow_mut(|queue| queue.push(mo));
    }
}

/// # Safety
///
/// Nothing may use the objects any more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RemoveAllMobjs() {
    // SAFETY: see above
    unsafe {
        while !mobjlisthead.is_null() {
            let mo = mobjlisthead;

            P_UnsetThingFinally(mo);

            RemoveMobjFromList(mo);

            (*mo).refcount = 0;
            DeleteMobj(mo);
        }
    }
}

/// # Safety
///
/// Nothing may use the items in the list any more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RemoveItemsInQue() {
    // SAFETY: see above
    unsafe {
        while !itemquehead.is_null() {
            let tmp = itemquehead;
            itemquehead = (*itemquehead).next;
            bridge_delete_iteminque(tmp);
        }
    }
}

//
// GAME SPAWN FUNCTIONS
//

/// Lets the object start up to three tics earlier, so that not all look the same.
unsafe fn randomise_tics(th: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*th).tics -= P_Random() & 3;

        if (*th).tics < 1 {
            (*th).tics = 1;
        }
    }
}

/// # Safety
///
/// The level must be loaded, and the definition must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SpawnPuff(
    x: f32,
    y: f32,
    z: f32,
    puff: *const mobjtype_c,
    angle: angle_t,
) {
    // SAFETY: see above
    unsafe {
        let z = z + P_RandomNegPos() as f32 / 80.0;

        // -ACB- 1998/08/06 Specials table for non-negotiables....
        let th = P_MobjCreateObject(x, y, z, puff);

        // -AJA- 1999/07/14: DDF-itised.
        (*th).mom.z = (*puff).float_speed;

        // -AJA- 2011/03/14: set the angle
        (*th).angle = angle;

        randomise_tics(th);
    }
}

/// -KM- 1998/11/25 Made more violent. :-)
/// -KM- 1999/01/31 Different blood objects for different mobjs.
///
/// # Safety
///
/// The level must be loaded, and the definition must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SpawnBlood(
    x: f32,
    y: f32,
    z: f32,
    damage: f32,
    angle: angle_t,
    blood: *const mobjtype_c,
) {
    // SAFETY: see above
    unsafe {
        let mut z = z;
        let mut angle = angle.wrapping_add(ANG180);

        let count = if level_flags.more_blood {
            ((M_Random() % 7) as f32 + (damage / 4.0).max(7.0)) as c_int
        } else {
            1
        };

        for num in (0..count).rev() {
            z += P_RandomNegPos() as f32 / 64.0;

            angle = angle.wrapping_add((P_RandomNegPos() * (ANG1 / 2)) as angle_t);

            let th = P_MobjCreateObject(x, y, z, blood);

            P_SetMobjDirAndSpeed(th, angle, (num as f32 + 12.0) / 6.0, num as f32 / 4.0);

            randomise_tics(th);

            for limit in [12.0, 8.0] {
                if damage <= limit && !is_removed(th) && !(*th).next_state.is_null() {
                    P_SetMobjState(th, next_state_number(th));
                }
            }
        }
    }
}

/// Replacement procedure for P_RespawnSpecials, uses a linked list to go through
/// the item-respawn-que. The time until respawn (in tics) is decremented every tic,
/// when the item-in-the-que has a time of zero is it respawned.
///
/// -ACB- 1998/07/30 Procedure written.
/// -KM- 1999/01/31 Custom respawn fog.
///
/// # Safety
///
/// The level must be loaded.
pub unsafe fn P_MobjItemRespawn() {
    // SAFETY: see above
    unsafe {
        // only respawn items in deathmatch or if itemrespawn
        if !(deathmatch >= 2 || level_flags.itemrespawn) {
            return;
        }

        // lets start from the beginning....
        let mut cur = itemquehead;
        while !cur.is_null() {
            let next = (*cur).next;

            (*cur).time -= 1;

            if (*cur).time <= 0 {
                // no time left, so respawn object
                respawn_item(cur);
            }

            cur = next;
        }
    }
}

/// Creates the object of this item, and removes the item from the list.  A part of
/// `P_MobjItemRespawn` in C++.
unsafe fn respawn_item(cur: *mut iteminque_t) {
    // SAFETY: see above
    unsafe {
        let spawnpoint = (*cur).spawnpoint;
        let spawnpoint_t { x, y, z, .. } = spawnpoint;

        let objtype = spawnpoint.info;

        if objtype.is_null() {
            I_Error("P_MobjItemRespawn: No such item type!");
        }

        // spawn a teleport fog at the new spot
        SYS_ASSERT!(!(*objtype).respawneffect.is_null());
        P_MobjCreateObject(x, y, z, (*objtype).respawneffect);

        // -ACB- 1998/08/06 Use MobjCreateObject
        let mo = P_MobjCreateObject(x, y, z, objtype);

        (*mo).angle = spawnpoint.angle;
        (*mo).vertangle = spawnpoint.vertangle;
        (*mo).spawnpoint = spawnpoint;

        // Taking this item-in-que out of the que, remove
        // any references by the previous and next items to
        // the current one.....

        if !(*cur).next.is_null() {
            (*(*cur).next).prev = (*cur).prev;
        }

        if !(*cur).prev.is_null() {
            (*(*cur).prev).next = (*cur).next;
        } else {
            itemquehead = (*cur).next;
        }

        bridge_delete_iteminque(cur);
    }
}

/// This procedure only is used when a flying missile is removed because
/// it "hit" a wall or ceiling that in the simulation acts as a sky. The
/// only major differences with P_RemoveMobj are that now item respawn check
/// is not done (not needed) and any sound will continue playing despite
/// the fact the missile has been removed: This is only done due to the
/// fact that a missile in reality would continue flying through a sky and
/// you should still be able to hear it.
///
/// -ACB- 1998/07/31 Procedure written.
/// -AJA- 1999/09/15: Functionality subsumed by DoRemoveMobj.
/// -ES- 1999/10/24 Removal Queue.
unsafe fn P_MobjRemoveMissile(missile: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        P_RemoveMobj(missile);

        (*missile).mom = NO_MOMENTUM;

        (*missile).flags &= !(MF_MISSILE | MF_TOUCHY);
        (*missile).extendedflags &= !EF_BOUNCE;
    }
}

/// Creates a Map Object (MOBJ) at the specified location, with the
/// specified type (given by DDF).  The special z values ONFLOORZ and
/// ONCEILINGZ are recognised and handled appropriately.
///
/// -ACB- 1998/08/02 Procedure written.
///
/// # Safety
///
/// The level must be loaded, and the definition must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_MobjCreateObject(
    x: f32,
    y: f32,
    z: f32,
    info: *const mobjtype_c,
) -> *mut mobj_t {
    // SAFETY: see above
    unsafe {
        // all fields are 0
        let mobj = bridge_new_mobj();

        (*mobj).info = info;
        (*mobj).x = x;
        (*mobj).y = y;
        (*mobj).radius = (*info).radius;
        (*mobj).height = (*info).height;
        (*mobj).flags = (*info).flags;
        (*mobj).health = (*info).spawnhealth;
        (*mobj).speed = (*info).speed;
        (*mobj).fuse = (*info).fuse;
        (*mobj).side = (*info).side;
        (*mobj).model_skin = (*info).model_skin;
        (*mobj).model_last_frame = -1;

        if level_flags.fastparm {
            (*mobj).speed *= (*info).fast;
        }

        // -ACB- 1998/06/25 new mobj Stuff (1998/07/11 - invisibility added)
        (*mobj).extendedflags = (*info).extendedflags;
        (*mobj).hyperflags = (*info).hyperflags;
        (*mobj).visibility = (*info).translucency;
        (*mobj).vis_target = (*info).translucency;

        (*mobj).currentattack = ptr::null();
        (*mobj).on_ladder = -1;

        if gameskill != sk_nightmare {
            (*mobj).reactiontime = (*info).reactiontime;
        }

        (*mobj).lastlook = P_Random() % MAXPLAYERS as c_int;

        //
        // Do not set the state with P_SetMobjState,
        // because action routines can not be called yet
        //
        // if we have a spawnstate use that; else try the meanderstate
        // -ACB- 1998/09/06
        //
        // -AJA- So that the first action gets executed, the `next_state'
        //       is set to the first state and `tics' set to 0.
        //
        let stnum = if (*info).spawn_state != S_NULL {
            (*info).spawn_state
        } else if (*info).meander_state != S_NULL {
            (*info).meander_state
        } else {
            (*info).idle_state
        };
        let st = states.add(stnum as usize);

        (*mobj).state = st;
        (*mobj).tics = 0;
        (*mobj).next_state = st;

        SYS_ASSERT!(!is_removed(mobj));

        // enable usable items
        if (*mobj).extendedflags & EF_USABLE != 0 {
            (*mobj).flags |= MF_TOUCHY;
        }

        // handle dynamic lights
        {
            let dinfo = &raw const (*info).dlight[0];

            if (*dinfo).r#type != DLITE_None {
                (*mobj).dlight.target = (*dinfo).radius;
                (*mobj).dlight.r = (*dinfo).radius;
                (*mobj).dlight.color = (*dinfo).colour;

                // leave 'shader' field as NULL : renderer will create it
            }
        }

        // set subsector and/or block links
        P_SetThingPosition(mobj);

        // -AJA- 1999/07/30: Updated for extra floors.

        let sec = (*(*mobj).subsector).sector;

        (*mobj).z = P_ComputeThingGap(
            mobj,
            sec,
            z,
            &raw mut (*mobj).floorz,
            &raw mut (*mobj).ceilingz,
        );

        // Find the real players height (TELEPORT WEAPONS).
        (*mobj).origheight = z;

        // update totals for countable items.  Doing it here means that
        // things spawned dynamically can be counted as well.  Whilst this
        // has its dangers, at least it is consistent (more than can be said
        // when RTS comes into play -- trying to second guess which
        // spawnthings should not be counted just doesn't work).

        if (*mobj).flags & MF_COUNTKILL != 0 {
            bridge_add_total_kill();
        }

        if (*mobj).flags & MF_COUNTITEM != 0 {
            bridge_add_total_item();
        }

        //
        // -ACB- 1998/08/27 Mobj Linked-List Addition
        //
        // A useful way of cycling through the current things without
        // having to deref everything using thinkers.
        //
        // -AJA- 1999/09/15: now adds to _head_ of list (for speed).
        //
        AddMobjToList(mobj);

        mobj
    }
}

/// Returns the sound category for an object.
///
/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_MobjGetSfxCategory(mo: *const mobj_t) -> c_int {
    // SAFETY: see above
    unsafe {
        if !(*mo).player.is_null() {
            if (*mo).player == players[displayplayer as usize] {
                return SNCAT_Player;
            }

            SNCAT_Opponent
        } else if (*mo).extendedflags & EF_MONSTER != 0 {
            SNCAT_Monster
        } else {
            SNCAT_Object
        }
    }
}
