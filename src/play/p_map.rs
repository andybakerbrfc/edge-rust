//! Movement, collision handling. Shooting and aiming
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_map.cc`.
//!
//! -AJA- 1999/07/19: Removed P_LineOpening.  Gaps are now stored
//!       in line_t, and updated whenever sector heights change.
//!
//! -AJA- 1999/07/21: Replaced some non-critical P_Randoms with M_Random.
//!
//! -AJA- 1999/07/30: Big changes for extra floor handling. Split
//!       P_CheckPosition into two new routines (one handling absolute
//!       positions, the other handling relative positions). Split the
//!       PIT_Check* routines similiarly.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::cell::RefCell;
use std::ffi::{c_int, c_void};
use std::ptr;

use crate::bridge::I_Error;
use crate::m_bbox::{BOXBOTTOM, BOXLEFT, BOXRIGHT, BOXTOP};
use crate::m_math::{M_ATan, M_Cos, M_Sin, M_Tan, angle_t};
use crate::play::SYS_ASSERT;
use crate::play::constants::{
    AA_MLOOK, AA_OFF, ANG180, DI_NODIR, MLF_BlockMonsters, MLF_Blocking, MLF_PassThru,
    MLF_ShootBlock, MLF_TwoSided, S_NULL, ST_HORIZONTAL, ST_VERTICAL,
};
use crate::play::cpp::{S_StartFX, bridge_stomp_forced_off, level_flags, skyflatimage};
use crate::play::ddf::attack::AF_NoTriggerLines;
use crate::play::ddf::line::{
    EXFL_Liquid, EXFL_Thick, PORTFX_Standard, line_shootable, line_walkable,
};
use crate::play::ddf::thing::{
    EF_BLOCKSHOTS, EF_CLIMBABLE, EF_CROSSLINES, EF_EDGEWALKER, EF_EXPLODEIMMUNE, EF_GIBBED,
    EF_MONSTER, EF_NORESURRECT, EF_TUNNEL, EF_USABLE, EF_WATERWALKER, HF_NO_AUTOAIM, HF_OLD_AVATAR,
    HF_PASSMISSILE, HF_SIDEIMMUNE, MF_CORPSE, MF_DROPOFF, MF_DROPPED, MF_FLOAT, MF_MISSILE,
    MF_NOBLOOD, MF_NOCLIP, MF_PICKUP, MF_SHOOTABLE, MF_SKULLFLY, MF_SOLID, MF_SPECIAL, MF_TELEPORT,
    MF_TOUCHY, damage_c, mobjtype_c,
};
use crate::play::e_player::player_t;
use crate::play::p_action::{
    P_BulletContact, P_MissileContact, P_SlammedIntoObject, P_TouchyContact, P_UseThing,
};
use crate::play::p_blockmap::{
    P_BlockLinesIterator, P_BlockThingsIterator, P_ChangeThingPosition, P_PathTraverse,
    PT_ADDLINES, PT_ADDTHINGS, intercept_t, trace,
};
use crate::play::p_enemy::direction_speed;
use crate::play::p_inter::{P_DamageMobj, P_TelefragMobj, P_ThrustMobj, P_TouchSpecialThing};
use crate::play::p_maputl::{
    P_ApproxDistance_2D, P_ApproxSlope, P_BoxOnLineSide, P_ComputeThingGap, P_FindThingGap,
    P_FloodExtraFloors, P_PointOnDivlineSide, P_RecomputeGapsAroundSector,
};
use crate::play::p_mobj::{
    MO_MIDZ, P_MobjCreateObject, P_MobjGetSfxCategory, P_RemoveMobj, P_SetMobjStateDeferred,
    P_SpawnBlood, P_SpawnPuff, mobj_t,
};
use crate::play::p_plane::P_SectorIsLowering;
use crate::play::p_setup::lines;
use crate::play::p_sight::{P_CheckSight, P_CheckSightApproxVert};
use crate::play::p_spec::{P_CrossSpecialLine, P_ShootSpecialLine, P_UseSpecialLine};
use crate::play::p_tick::leveltime;
use crate::play::r_defs::{divline_t, extrafloor_t, line_t, sector_t, subsector_t, surface_t};
use crate::play::r_misc::{R_PointInSubsector, R_PointToAngle};
use crate::random::M_Random;

const RAISE_RADIUS: f32 = 32.0;

// From cpp/src/p_local.h

const USERANGE: f32 = 64.0;
pub const MISSILERANGE: f32 = 2000.0;

pub const ONFLOORZ: f32 = c_int::MIN as f32;
pub const ONCEILINGZ: f32 = c_int::MAX as f32;

// The functions which the iterators call share their data in `static mut` variables,
// as in C++.  They can change while one of these functions runs: an object which
// is hit can die, and its actions can move or shoot something else.  That is why the
// fields are always read again, and nothing has a reference to them.

struct try_move_info_t {
    // --- input --

    // thing trying to move
    mover: *mut mobj_t,
    flags: c_int,
    extflags: c_int,

    // attempted destination
    x: f32,
    y: f32,
    z: f32,

    bbox: [f32; 4],

    // --- output ---
    sub: *mut subsector_t,

    // vertical space over all contacted lines
    floorz: f32,
    ceilnz: f32,
    dropoff: f32,

    // objects that end up above and below us
    above: *mut mobj_t,
    below: *mut mobj_t,

    // -AJA- FIXME: this is a "quick fix" (hack).  If only one line is
    // hit, and TryMove decides the move is impossible, then we know
    // this line must be the blocking line.  Real solution ?  Probably
    // to move most of the checks from TryMove into CheckRelLine.  It
    // definitely needs a lot of consideration.
    line_which: *mut line_t,
    line_count: c_int,
}

static mut tm_I: try_move_info_t = try_move_info_t {
    mover: ptr::null_mut(),
    flags: 0,
    extflags: 0,
    x: 0.0,
    y: 0.0,
    z: 0.0,
    bbox: [0.0; 4],
    sub: ptr::null_mut(),
    floorz: 0.0,
    ceilnz: 0.0,
    dropoff: 0.0,
    above: ptr::null_mut(),
    below: ptr::null_mut(),
    line_which: ptr::null_mut(),
    line_count: 0,
};

#[unsafe(no_mangle)]
pub static mut mobj_hit_sky: bool = false;
#[unsafe(no_mangle)]
pub static mut blockline: *mut line_t = ptr::null_mut();

/// If "floatok" true, move would be ok if at float_destz.
pub static mut floatok: bool = false;
pub static mut float_destz: f32 = 0.0;

thread_local! {
    // keep track of special lines as they are hit,
    // but don't process them until the move is proven valid

    /// List of special lines that have been hit.  `spechit` in C++.
    static SPECHIT: RefCell<Vec<*mut line_t>> = const { RefCell::new(Vec::new()) };
}

/// The number of special lines which the last movement hit.
#[unsafe(no_mangle)]
pub extern "C" fn P_SpecHitCount() -> c_int {
    SPECHIT.with_borrow(|list| list.len() as c_int)
}

/// Does something with each special line which the last movement hit, the last one
/// first.  This can move an object, which makes a new list.  It then continues
/// with the lines of the new list, like the iterator in C++.
///
/// # Safety
///
/// `func` must be safe to call with the lines of the level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SpecHitIterator(
    func: unsafe extern "C" fn(*mut line_t, *mut c_void),
    data: *mut c_void,
) {
    for_each_spechit(|ld| {
        // SAFETY: the caller promises it
        unsafe { func(ld, data) }
    });
}

/// `P_SpecHitIterator` for Rust.
pub fn for_each_spechit(mut func: impl FnMut(*mut line_t)) {
    let mut index = SPECHIT.with_borrow(Vec::len);

    while index > 0 {
        index -= 1;

        let Some(ld) = SPECHIT.with_borrow(|list| list.get(index).copied()) else {
            break;
        };
        func(ld);
    }
}

#[derive(Clone, Copy)]
struct shoot_trav_info_t {
    source: *mut mobj_t,

    range: f32,
    start_z: f32,
    angle: angle_t,
    slope: f32,
    topslope: f32,
    bottomslope: f32,
    forced: bool,

    damage: f32,
    damtype: *const damage_c,
    puff: *const mobjtype_c,
    prev_z: f32,

    // output field:
    target: *mut mobj_t,
}

const NO_SHOT: shoot_trav_info_t = shoot_trav_info_t {
    source: ptr::null_mut(),
    range: 0.0,
    start_z: 0.0,
    angle: 0,
    slope: 0.0,
    topslope: 0.0,
    bottomslope: 0.0,
    forced: false,
    damage: 0.0,
    damtype: ptr::null(),
    puff: ptr::null(),
    prev_z: 0.0,
    target: ptr::null_mut(),
};

static mut shoot_I: shoot_trav_info_t = NO_SHOT;
static mut aim_I: shoot_trav_info_t = NO_SHOT;

// All unsafe functions below have the same condition.  The public ones repeat it.
//
// # Safety
//
// The level must be loaded, and the objects must exist.

/// convenience function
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

/// A macro in C++.
///
/// # Safety
///
/// The surface must exist.
pub unsafe fn IS_SKY(plane: *const surface_t) -> bool {
    // SAFETY: see above
    unsafe { ptr::eq((*plane).image, skyflatimage) }
}

/// The height from which an object shoots.  C++ has this code four times.
unsafe fn shot_height(mo: *const mobj_t) -> f32 {
    // SAFETY: see above
    unsafe {
        if !(*mo).info.is_null() {
            (*mo).z + (*mo).height * (*(*mo).info).shotheight
        } else {
            (*mo).z + (*mo).height / 2.0 + 8.0
        }
    }
}

/// Is the thing too far away from `tm_I` to touch the mover?
unsafe fn misses_mover(thing: *const mobj_t) -> bool {
    // SAFETY: see above
    unsafe {
        let blockdist = (*thing).radius + (*tm_I.mover).radius;

        ((*thing).x - tm_I.x).abs() >= blockdist || ((*thing).y - tm_I.y).abs() >= blockdist
    }
}

/// The box around the destination of `tm_I`.
unsafe fn set_bbox(x: f32, y: f32, r: f32) {
    // SAFETY: see above
    unsafe {
        tm_I.bbox[BOXLEFT] = x - r;
        tm_I.bbox[BOXBOTTOM] = y - r;
        tm_I.bbox[BOXRIGHT] = x + r;
        tm_I.bbox[BOXTOP] = y + r;
    }
}

/// Does the line touch the box of `tm_I`?
unsafe fn touches_line(ld: *const line_t) -> bool {
    // SAFETY: see above
    unsafe {
        let bbox = tm_I.bbox;
        P_BoxOnLineSide(&bbox, ld) == -1
    }
}

//
// TELEPORT MOVE
//

unsafe extern "C" fn PIT_StompThing(thing: *mut mobj_t, _data: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        if (*thing).flags & MF_SHOOTABLE == 0 {
            return true;
        }

        // check we aren't trying to stomp ourselves
        if thing == tm_I.mover {
            return true;
        }

        // ignore old avatars (for Hub reloads), which get removed after loading
        if (*thing).hyperflags & HF_OLD_AVATAR != 0 {
            return true;
        }

        // check to see we hit it
        if misses_mover(thing) {
            return true; // no, we did not
        }

        // -AJA- 1999/07/30: True 3d gameplay checks.
        if level_flags.true3dgameplay {
            if tm_I.z >= (*thing).z + (*thing).height {
                // went over
                tm_I.floorz = tm_I.floorz.max((*thing).z + (*thing).height);
                return true;
            }

            if tm_I.z + (*tm_I.mover).height <= (*thing).z {
                // went under
                tm_I.ceilnz = tm_I.ceilnz.min((*thing).z);
                return true;
            }
        }

        if (*tm_I.mover).player.is_null() && bridge_stomp_forced_off() {
            return false;
        }

        P_TelefragMobj(thing, tm_I.mover, ptr::null());
        true
    }
}

/// Kill anything occupying the position
///
/// # Safety
///
/// The level must be loaded, and the object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_TeleportMove(thing: *mut mobj_t, x: f32, y: f32, z: f32) -> bool {
    // SAFETY: see above
    unsafe {
        tm_I.mover = thing;
        tm_I.flags = (*thing).flags;
        tm_I.extflags = (*thing).extendedflags;

        tm_I.x = x;
        tm_I.y = y;
        tm_I.z = z;

        tm_I.sub = R_PointInSubsector(x, y);

        P_ComputeThingGap(
            thing,
            (*tm_I.sub).sector,
            z,
            &raw mut tm_I.floorz,
            &raw mut tm_I.ceilnz,
        );

        // The base floor/ceiling is from the subsector that contains the point.
        // Any contacted lines the step closer together will adjust them.
        tm_I.dropoff = tm_I.floorz;
        tm_I.above = ptr::null_mut();
        tm_I.below = ptr::null_mut();

        // -ACB- 2004/08/01 Don't think this is needed
        //	spechit.ZeroiseCount();

        let r = (*thing).radius;

        if !P_BlockThingsIterator(x - r, y - r, x + r, y + r, PIT_StompThing, ptr::null_mut()) {
            return false;
        }

        // everything on the spot has been stomped,
        // so link the thing into its new position

        (*thing).floorz = tm_I.floorz;
        (*thing).ceilingz = tm_I.ceilnz;

        P_ChangeThingPosition(thing, x, y, z);

        true
    }
}

//
// ABSOLUTE POSITION CLIPPING
//

unsafe extern "C" fn PIT_CheckAbsLine(ld: *mut line_t, _data: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        if !touches_line(ld) {
            return true;
        }

        // The spawning thing's position touches the given line.
        // If this should not be allowed, return false.

        if !(*tm_I.mover).player.is_null()
            && !(*ld).special.is_null()
            && (*(*ld).special).portal_effect & PORTFX_Standard != 0
        {
            return true;
        }

        if (*ld).backsector.is_null() || (*ld).gap_num == 0 {
            return false; // one sided line
        }

        if tm_I.extflags & EF_CROSSLINES != 0 {
            if (*ld).flags & MLF_ShootBlock != 0 && tm_I.flags & MF_MISSILE != 0 {
                return false;
            }
        } else {
            // explicitly blocking everything ?
            if (*ld).flags & MLF_Blocking != 0 {
                return false;
            }

            // block monsters only ?
            if tm_I.extflags & EF_MONSTER != 0 && (*ld).flags & MLF_BlockMonsters != 0 {
                return false;
            }
        }

        // does the thing fit in one of the line gaps ?
        for i in 0..(*ld).gap_num {
            let gap = *(*ld).gaps.add(i as usize);

            // -AJA- FIXME: this ONFLOORZ stuff is a DIRTY HACK!
            if tm_I.z == ONFLOORZ || tm_I.z == ONCEILINGZ {
                if (*tm_I.mover).height <= gap.c - gap.f {
                    return true;
                }
            } else if gap.f <= tm_I.z && tm_I.z + (*tm_I.mover).height <= gap.c {
                return true;
            }
        }

        false
    }
}

unsafe extern "C" fn PIT_CheckAbsThing(thing: *mut mobj_t, _data: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        if thing == tm_I.mover {
            return true;
        }

        if (*thing).flags & (MF_SOLID | MF_SHOOTABLE) == 0 {
            return true;
        }

        // Check that we didn't hit it
        if misses_mover(thing) {
            return true; // no we missed this thing
        }

        // -AJA- FIXME: this ONFLOORZ stuff is a DIRTY HACK!
        if tm_I.z != ONFLOORZ && tm_I.z != ONCEILINGZ {
            // -KM- 1998/9/19 True 3d gameplay checks.
            if tm_I.flags & MF_MISSILE != 0 || level_flags.true3dgameplay {
                // overhead ?
                if tm_I.z >= (*thing).z + (*thing).height {
                    return true;
                }

                // underneath ?
                if tm_I.z + (*tm_I.mover).height <= (*thing).z {
                    return true;
                }
            }
        }

        let solid = (*thing).flags & MF_SOLID != 0;

        // check for missiles making contact
        // -ACB- 1998/08/04 Procedure for missile contact

        if !(*tm_I.mover).source.is_null() && (*tm_I.mover).source == thing {
            return true;
        }

        if tm_I.flags & MF_MISSILE != 0 {
            return missile_hits_thing(thing, solid);
        }

        // -AJA- 2000/06/09: Follow MBF semantics: allow the non-solid
        // moving things to pass through solid things.
        !solid || (*thing).flags & MF_NOCLIP != 0 || tm_I.flags & MF_SOLID == 0
    }
}

/// The missile of `tm_I` touches a thing.  Returns true if it can move on.  The same
/// code is in `PIT_CheckAbsThing` and `PIT_CheckRelThing` in C++.
unsafe fn missile_hits_thing(thing: *mut mobj_t, solid: bool) -> bool {
    // SAFETY: see above
    unsafe {
        // ignore the missile's shooter
        if !(*tm_I.mover).source.is_null() && (*tm_I.mover).source == thing {
            return true;
        }

        if (*thing).hyperflags & HF_PASSMISSILE != 0 && level_flags.pass_missile {
            return true;
        }

        // thing isn't shootable, return depending on if the thing is solid.
        if (*thing).flags & MF_SHOOTABLE == 0 {
            return !solid;
        }

        if P_MissileContact(tm_I.mover, thing) < 0 {
            return true;
        }

        tm_I.extflags & EF_TUNNEL != 0
    }
}

/// Check whether the thing can be placed at the absolute position
/// (x,y,z).  Makes no assumptions about the thing's current position.
///
/// This is purely informative, nothing is modified, nothing is picked
/// up, no special lines are recorded, no special things are touched, and
/// no information (apart from true/false) is returned.
///
/// Only used for checking if an object can be spawned at a
/// particular location.
///
/// # Safety
///
/// The level must be loaded, and the object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_CheckAbsPosition(thing: *mut mobj_t, x: f32, y: f32, z: f32) -> bool {
    // SAFETY: see above
    unsafe {
        // can go anywhere
        if (*thing).flags & MF_NOCLIP != 0 {
            return true;
        }

        tm_I.mover = thing;
        tm_I.flags = (*thing).flags;
        tm_I.extflags = (*thing).extendedflags;

        tm_I.x = x;
        tm_I.y = y;
        tm_I.z = z;

        tm_I.sub = R_PointInSubsector(x, y);

        let r = (*tm_I.mover).radius;

        set_bbox(x, y, r);

        // check things first.

        if !P_BlockThingsIterator(
            x - r,
            y - r,
            x + r,
            y + r,
            PIT_CheckAbsThing,
            ptr::null_mut(),
        ) {
            return false;
        }

        // check lines

        P_BlockLinesIterator(
            x - r,
            y - r,
            x + r,
            y + r,
            PIT_CheckAbsLine,
            ptr::null_mut(),
        )
    }
}

//
// RELATIVE MOVEMENT CLIPPING
//

unsafe extern "C" fn PIT_CheckRelLine(ld: *mut line_t, _data: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        // Adjusts tm_I.floorz & tm_I.ceilnz as lines are contacted

        if !touches_line(ld) {
            return true;
        }

        // A line has been hit

        // The moving thing's destination position will cross the given line.
        // If this should not be allowed, return false.
        // If the line is special, keep track of it
        // to process later if the move is proven ok.
        // NOTE: specials are NOT sorted by order,
        // so two special lines that are only 8 pixels apart
        // could be crossed in either order.

        let mover = tm_I.mover;
        let is_player = !(*mover).player.is_null();
        let special = (*ld).special;

        if is_player && !special.is_null() && (*special).portal_effect & PORTFX_Standard != 0 {
            return true;
        }

        if (*ld).backsector.is_null() {
            blockline = ld;

            // one sided line
            return false;
        }

        if tm_I.extflags & EF_CROSSLINES != 0 {
            if (*ld).flags & MLF_ShootBlock != 0 && tm_I.flags & MF_MISSILE != 0 {
                blockline = ld;
                return false;
            }
        } else {
            // explicitly blocking everything ?
            // or just blocking monsters ?

            if (*ld).flags & MLF_Blocking != 0
                || ((*ld).flags & MLF_BlockMonsters != 0 && tm_I.extflags & EF_MONSTER != 0)
            {
                blockline = ld;
                return false;
            }
        }

        let front = (*ld).frontsector;
        let back = (*ld).backsector;

        // -AJA- for players, disable stepping up onto a lowering sector
        if is_player && (*front).f_h != (*back).f_h {
            let blocks = |sec: *mut sector_t| (*mover).z < (*sec).f_h && P_SectorIsLowering(sec);

            if blocks(front) || blocks(back) {
                blockline = ld;
                return false;
            }
        }

        // handle ladders (players only !)
        if is_player && !special.is_null() && (*special).ladder.height > 0.0 {
            let z1 = (*front).f_h + (*(*ld).side[0]).middle.offset.y;
            let z2 = z1 + (*special).ladder.height;

            let pz1 = (*mover).z;
            let pz2 = (*mover).z + (*mover).height;

            // can we reach the ladder ?
            if !(pz1 > z2 || pz2 < z1) {
                // FIXME: if more than one ladder, choose best one

                (*mover).on_ladder = ld.offset_from(lines) as c_int;
            }
        }

        // if contacted a special line, add it to the list
        if !special.is_null() {
            SPECHIT.with_borrow_mut(|list| list.push(ld));
        }

        // check for hitting a sky-hack line
        {
            let (f1, c1) = ((*front).f_h, (*front).c_h);
            let (f2, c2) = ((*back).f_h, (*back).c_h);

            if c1 != c2
                && IS_SKY(&raw const (*front).ceil)
                && IS_SKY(&raw const (*back).ceil)
                && tm_I.z > c1.min(c2)
            {
                mobj_hit_sky = true;
            }

            if f1 != f2
                && IS_SKY(&raw const (*front).floor)
                && IS_SKY(&raw const (*back).floor)
                && tm_I.z + (*mover).height < f1.max(f2)
            {
                mobj_hit_sky = true;
            }
        }

        // CHOOSE GAP
        //
        // If this line borders a sector with multiple floors, then there will
        // be multiple gaps and we must choose one here, based on the thing's
        // current position (esp. Z).

        let i = P_FindThingGap(
            (*ld).gaps,
            c_int::from((*ld).gap_num),
            tm_I.z,
            tm_I.z + (*mover).height,
        );

        // gap has been chosen. apply it.

        if i >= 0 {
            let gap = *(*ld).gaps.add(i as usize);

            if gap.f >= tm_I.floorz {
                tm_I.floorz = gap.f;
                tm_I.below = ptr::null_mut();
            }

            if gap.c < tm_I.ceilnz {
                tm_I.ceilnz = gap.c;
            }

            if gap.f < tm_I.dropoff {
                tm_I.dropoff = gap.f;
            }
        } else {
            tm_I.ceilnz = tm_I.floorz;
        }

        if tm_I.ceilnz < tm_I.floorz + (*mover).height {
            blockline = ld;
        }

        if blockline.is_null() {
            if tm_I.line_count == 0 {
                tm_I.line_which = ld;
            }

            tm_I.line_count += 1;
        }

        true
    }
}

unsafe extern "C" fn PIT_CheckRelThing(thing: *mut mobj_t, _data: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        if thing == tm_I.mover {
            return true;
        }

        if (*thing).flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE | MF_TOUCHY) == 0 {
            return true;
        }

        // Check that we didn't hit it
        if misses_mover(thing) {
            return true; // no we missed this thing
        }

        // -KM- 1998/9/19 True 3d gameplay checks.
        if level_flags.true3dgameplay && (*thing).flags & MF_SPECIAL == 0 {
            let top_z = (*thing).z + (*thing).height;

            // see if we went over
            if tm_I.z >= top_z {
                if top_z > tm_I.floorz && (*thing).flags & MF_MISSILE == 0 {
                    tm_I.floorz = top_z;
                    tm_I.below = thing;
                }
                return true;
            }

            // see if we went underneath
            if tm_I.z + (*tm_I.mover).height <= (*thing).z {
                if (*thing).z < tm_I.ceilnz && (*thing).flags & MF_MISSILE == 0 {
                    tm_I.ceilnz = (*thing).z;
                }
                return true;
            }

            // -AJA- 1999/07/21: allow climbing on top of things.

            if top_z > tm_I.floorz
                && (*thing).extendedflags & EF_CLIMBABLE != 0
                && (!(*tm_I.mover).player.is_null() || tm_I.extflags & EF_MONSTER != 0)
                && (tm_I.flags & MF_DROPOFF != 0 || tm_I.extflags & EF_EDGEWALKER != 0)
                && tm_I.z + (*(*tm_I.mover).info).step_size >= top_z
            {
                tm_I.floorz = top_z;
                tm_I.below = thing;
                return true;
            }
        }

        // check for skulls slamming into things
        // -ACB- 1998/08/04 Use procedure
        // -KM- 1998/09/01 After I noticed Skulls slamming into boxes of rockets...

        let solid = (*thing).flags & MF_SOLID != 0;

        if tm_I.flags & MF_SKULLFLY != 0 && solid {
            P_SlammedIntoObject(tm_I.mover, thing);

            // stop moving
            return false;
        }

        // check for missiles making contact
        // -ACB- 1998/08/04 Procedure for missile contact

        if tm_I.flags & MF_MISSILE != 0 {
            // see if it went over / under
            if tm_I.z > (*thing).z + (*thing).height {
                return true; // overhead
            }

            if tm_I.z + (*tm_I.mover).height < (*thing).z {
                return true; // underneath
            }

            return missile_hits_thing(thing, solid);
        }

        // check for special pickup
        if tm_I.flags & MF_PICKUP != 0 && (*thing).flags & MF_SPECIAL != 0 {
            // can remove thing
            P_TouchSpecialThing(thing, tm_I.mover);
        }

        // -AJA- 1999/08/21: check for touchy objects.
        if (*thing).flags & MF_TOUCHY != 0
            && tm_I.flags & MF_SOLID != 0
            && (*thing).extendedflags & EF_USABLE == 0
        {
            P_TouchyContact(thing, tm_I.mover);
            return !solid;
        }

        // -AJA- 2000/06/09: Follow MBF semantics: allow the non-solid
        // moving things to pass through solid things.
        !solid || (*thing).flags & MF_NOCLIP != 0 || tm_I.flags & MF_SOLID == 0
    }
}

/// Checks whether the thing can be moved to the position (x,y), which is
/// assumed to be relative to the thing's current position.
///
/// This is purely informative, nothing is modified
/// (except things picked up).
///
/// Only used by P_TryMove and P_ThingHeightClip.
///
/// in:
///  a mobj_t (can be valid or invalid)
///  a position to be checked
///
/// during:
///  special things are touched if MF_PICKUP
///  early out on solid lines?
///
/// out:
///  tm_I.sub
///  tm_I.floorz
///  tm_I.ceilnz
///  tm_I.dropoff
///  tm_I.above
///  tm_I.below
///  speciallines[]
///  numspeciallines
unsafe fn P_CheckRelPosition(thing: *mut mobj_t, x: f32, y: f32) -> bool {
    // SAFETY: see above
    unsafe {
        mobj_hit_sky = false;
        blockline = ptr::null_mut();

        tm_I.mover = thing;
        tm_I.flags = (*thing).flags;
        tm_I.extflags = (*thing).extendedflags;

        tm_I.x = x;
        tm_I.y = y;
        tm_I.z = (*thing).z;

        tm_I.sub = R_PointInSubsector(x, y);

        let r = (*tm_I.mover).radius;

        set_bbox(x, y, r);

        // The base floor / ceiling is from the sector that contains the
        // point.  Any contacted lines the step closer together will adjust them.
        // -AJA- 1999/07/19: Extra floor support.
        P_ComputeThingGap(
            thing,
            (*tm_I.sub).sector,
            tm_I.z,
            &raw mut tm_I.floorz,
            &raw mut tm_I.ceilnz,
        );

        tm_I.dropoff = tm_I.floorz;
        tm_I.above = ptr::null_mut();
        tm_I.below = ptr::null_mut();
        tm_I.line_count = 0;

        // can go anywhere
        if tm_I.flags & MF_NOCLIP != 0 {
            return true;
        }

        SPECHIT.with_borrow_mut(Vec::clear);

        // -KM- 1998/11/25 Corpses aren't supposed to hang in the air...
        if tm_I.flags & (MF_NOCLIP | MF_CORPSE) == 0 {
            // check things first, possibly picking things up

            if !P_BlockThingsIterator(
                x - r,
                y - r,
                x + r,
                y + r,
                PIT_CheckRelThing,
                ptr::null_mut(),
            ) {
                return false;
            }
        }

        // check lines

        (*thing).on_ladder = -1;

        P_BlockLinesIterator(
            x - r,
            y - r,
            x + r,
            y + r,
            PIT_CheckRelLine,
            ptr::null_mut(),
        )
    }
}

/// If only one line was hit, it is the blocking line.
unsafe fn guess_blockline() {
    // SAFETY: see above
    unsafe {
        if blockline.is_null() && tm_I.line_count >= 1 {
            blockline = tm_I.line_which;
        }
    }
}

/// Attempt to move to a new position,
/// crossing special lines unless MF_TELEPORT is set.
///
/// # Safety
///
/// The level must be loaded, and the object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_TryMove(thing: *mut mobj_t, x: f32, y: f32) -> bool {
    // SAFETY: see above
    unsafe {
        let mut z = (*thing).z;

        floatok = false;

        // solid wall or thing ?
        if !P_CheckRelPosition(thing, x, y) {
            return false;
        }

        let fell_off_thing = !(*thing).below_mo.is_null() && tm_I.below.is_null();

        if (*thing).flags & MF_NOCLIP == 0 {
            if (*thing).height > tm_I.ceilnz - tm_I.floorz {
                // doesn't fit
                guess_blockline();
                return false;
            }

            floatok = true;
            float_destz = tm_I.floorz;

            let step_size = (*(*thing).info).step_size;

            if (*thing).flags & MF_TELEPORT == 0 && (*thing).z + (*thing).height > tm_I.ceilnz {
                // mobj must lower itself to fit.
                guess_blockline();
                return false;
            }

            if (*thing).flags & MF_TELEPORT == 0 && (*thing).z + step_size < tm_I.floorz {
                // too big a step up.
                guess_blockline();
                return false;
            }

            if !fell_off_thing
                && (*thing).flags & (MF_TELEPORT | MF_DROPOFF | MF_FLOAT) == 0
                && (*thing).z - step_size > tm_I.floorz
            {
                // too big a step down.
                return false;
            }

            if !fell_off_thing
                && (*thing).flags & (MF_DROPOFF | MF_FLOAT) == 0
                && (*thing).extendedflags & (EF_EDGEWALKER | EF_WATERWALKER) == 0
                && tm_I.floorz - tm_I.dropoff > step_size
                && (*thing).floorz - (*thing).dropoffz <= step_size
            {
                // don't stand over a dropoff.
                return false;
            }
        }

        // the move is ok, so link the thing into its new position

        let oldx = (*thing).x;
        let oldy = (*thing).y;
        (*thing).floorz = tm_I.floorz;
        (*thing).ceilingz = tm_I.ceilnz;
        (*thing).dropoffz = tm_I.dropoff;

        // -AJA- 1999/08/02: Improved MF_TELEPORT handling.
        if (*thing).flags & (MF_TELEPORT | MF_NOCLIP) != 0 {
            if z <= (*thing).floorz {
                z = (*thing).floorz;
            } else if z + (*thing).height > (*thing).ceilingz {
                z = (*thing).ceilingz - (*thing).height;
            }
        }

        P_ChangeThingPosition(thing, x, y, z);

        mobj_t::SetAboveMo(thing, tm_I.above);
        mobj_t::SetBelowMo(thing, tm_I.below);

        // if any special lines were hit, do the effect
        if P_SpecHitCount() != 0 && (*thing).flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
            // Thing doesn't change, so we check the notriggerlines flag once..
            if !(*thing).player.is_null()
                || (*thing).extendedflags & EF_MONSTER != 0
                || (*thing).currentattack.is_null()
                || (*(*thing).currentattack).flags & AF_NoTriggerLines == 0
            {
                for_each_spechit(|ld| {
                    // Shouldn't this always be a special?
                    if (*ld).special.is_null() {
                        return;
                    }

                    let side = PointOnLineSide((*thing).x, (*thing).y, ld);
                    let oldside = PointOnLineSide(oldx, oldy, ld);

                    if side != oldside {
                        if (*thing).flags & MF_MISSILE != 0 {
                            P_ShootSpecialLine(ld, oldside, (*thing).source);
                        } else {
                            P_CrossSpecialLine(ld, oldside, thing);
                        }
                    }
                });
            }
        }

        true
    }
}

/// Takes a valid thing and adjusts the thing->floorz, thing->ceilingz,
/// and possibly thing->z.
///
/// This is called for all nearby things whenever a sector changes height.
///
/// If the thing doesn't fit, the z will be set to the lowest value
/// and false will be returned.
unsafe fn P_ThingHeightClip(thing: *mut mobj_t) -> bool {
    // SAFETY: see above
    unsafe {
        let onfloor = ((*thing).z - (*thing).floorz).abs() < 1.0;

        P_CheckRelPosition(thing, (*thing).x, (*thing).y);

        (*thing).floorz = tm_I.floorz;
        (*thing).ceilingz = tm_I.ceilnz;
        (*thing).dropoffz = tm_I.dropoff;

        mobj_t::SetAboveMo(thing, tm_I.above);
        mobj_t::SetBelowMo(thing, tm_I.below);

        if onfloor {
            // walking monsters rise and fall with the floor
            (*thing).z = (*thing).floorz;
        } else {
            // don't adjust a floating monster unless forced to
            if (*thing).z + (*thing).height > (*thing).ceilingz {
                (*thing).z = (*thing).ceilingz - (*thing).height;
            }
        }

        (*thing).ceilingz - (*thing).floorz >= (*thing).height
    }
}

//
// SLIDE MOVE
//
// Allows the player to slide along any angled walls.
//
static mut bestslidefrac: f32 = 0.0;
static mut bestslideline: *mut line_t = ptr::null_mut();

static mut tmxmove: f32 = 0.0;
static mut tmymove: f32 = 0.0;

static mut slidemo: *mut mobj_t = ptr::null_mut();

/// Adjusts the xmove / ymove
/// so that the next move will slide along the wall.
unsafe fn HitSlideLine(ld: *mut line_t) {
    // SAFETY: see above
    unsafe {
        if (*ld).slopetype == ST_HORIZONTAL {
            tmymove = 0.0;
            return;
        }

        if (*ld).slopetype == ST_VERTICAL {
            tmxmove = 0.0;
            return;
        }

        let side = PointOnLineSide((*slidemo).x, (*slidemo).y, ld);

        let mut lineangle = R_PointToAngle(0.0, 0.0, (*ld).dx, (*ld).dy);

        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }

        let moveangle = R_PointToAngle(0.0, 0.0, tmxmove, tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);

        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        // I_Error ("SlideLine: ang>ANG180");

        let movelen = P_ApproxDistance_2D(tmxmove, tmymove);
        let newlen = movelen * M_Cos(deltaangle);

        tmxmove = newlen * M_Cos(lineangle);
        tmymove = newlen * M_Sin(lineangle);
    }
}

unsafe extern "C" fn PTR_SlideTraverse(r#in: *mut intercept_t, _dataptr: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        let ld = (*r#in).line;

        SYS_ASSERT!(!ld.is_null());

        if (*ld).flags & MLF_TwoSided == 0 {
            // hit the back side ?
            if PointOnLineSide((*slidemo).x, (*slidemo).y, ld) != 0 {
                return true;
            }
        }

        // -AJA- 1999/07/19: Gaps are now stored in line_t.

        for i in 0..(*ld).gap_num {
            let gap = *(*ld).gaps.add(i as usize);

            // check if it can fit in the space
            if (*slidemo).height > gap.c - gap.f {
                continue;
            }

            // check slide mobj is not too high
            if (*slidemo).z + (*slidemo).height > gap.c {
                continue;
            }

            // check slide mobj can step over
            if (*slidemo).z + (*(*slidemo).info).step_size < gap.f {
                continue;
            }

            return true;
        }

        // the line does block movement,
        // see if it is closer than best so far
        if (*r#in).frac < bestslidefrac {
            bestslidefrac = (*r#in).frac;
            bestslideline = ld;
        }

        // stop
        false
    }
}

/// The momx / momy move is bad, so try to slide along a wall.
///
/// Find the first line hit, move flush to it, and slide along it
///
/// -ACB- 1998/07/28 This is NO LONGER a kludgy mess; removed goto rubbish.
///
/// # Safety
///
/// The level must be loaded, and the object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SlideMove(mo: *mut mobj_t, x: f32, y: f32) {
    // SAFETY: see above
    unsafe {
        slidemo = mo;

        let mut dx = x - (*mo).x;
        let mut dy = y - (*mo).y;

        for _hitcount in 0..2 {
            let radius = (*mo).radius;

            // trace along the three leading corners
            let (leadx, trailx) = if dx > 0.0 {
                ((*mo).x + radius, (*mo).x - radius)
            } else {
                ((*mo).x - radius, (*mo).x + radius)
            };

            let (leady, traily) = if dy > 0.0 {
                ((*mo).y + radius, (*mo).y - radius)
            } else {
                ((*mo).y - radius, (*mo).y + radius)
            };

            bestslidefrac = 1.0001;

            for (x, y) in [(leadx, leady), (trailx, leady), (leadx, traily)] {
                P_PathTraverse(
                    x,
                    y,
                    x + dx,
                    y + dy,
                    PT_ADDLINES,
                    PTR_SlideTraverse,
                    ptr::null_mut(),
                );
            }

            // move up to the wall
            if bestslidefrac == 1.0001 {
                // the move must have hit the middle, so stairstep
                break; // goto stairstep
            }

            // fudge a bit to make sure it doesn't hit
            bestslidefrac -= 0.01;
            if bestslidefrac > 0.0 {
                let newx = dx * bestslidefrac;
                let newy = dy * bestslidefrac;

                if !P_TryMove(mo, (*mo).x + newx, (*mo).y + newy) {
                    break; // goto stairstep
                }
            }

            // Now continue along the wall.
            // First calculate remainder.
            bestslidefrac = 1.0 - (bestslidefrac + 0.01);

            if bestslidefrac > 1.0 {
                bestslidefrac = 1.0;
            }

            if bestslidefrac <= 0.0 {
                return;
            }

            tmxmove = dx * bestslidefrac;
            tmymove = dy * bestslidefrac;

            HitSlideLine(bestslideline); // clip the moves

            dx = tmxmove;
            dy = tmymove;

            if P_TryMove(mo, (*mo).x + tmxmove, (*mo).y + tmymove) {
                return;
            }
        }

        // stairstep: last ditch attempt
        if !P_TryMove(mo, (*mo).x, (*mo).y + dy) {
            P_TryMove(mo, (*mo).x + dx, (*mo).y);
        }
    }
}

/// Sets aim_I.target and slope when a target is aimed at.
unsafe extern "C" fn PTR_AimTraverse(r#in: *mut intercept_t, _dataptr: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        let dist = aim_I.range * (*r#in).frac;

        if dist < 0.01 {
            return true;
        }

        let ld = (*r#in).line;
        if !ld.is_null() {
            if (*ld).flags & MLF_TwoSided == 0 || (*ld).gap_num == 0 {
                return false; // stop
            }

            // Crosses a two sided line.
            // A two sided line will restrict
            // the possible target ranges.
            //
            // -AJA- 1999/07/19: Gaps are now kept in line_t.

            let front = (*ld).frontsector;
            let back = (*ld).backsector;

            if (*front).f_h != (*back).f_h {
                let maxfloor = (*front).f_h.max((*back).f_h);
                let slope = (maxfloor - aim_I.start_z) / dist;

                if slope > aim_I.bottomslope {
                    aim_I.bottomslope = slope;
                }
            }

            if (*front).c_h != (*back).c_h {
                let minceil = (*front).c_h.min((*back).c_h);
                let slope = (minceil - aim_I.start_z) / dist;

                if slope < aim_I.topslope {
                    aim_I.topslope = slope;
                }
            }

            // stop, or shot continues
            return aim_I.topslope > aim_I.bottomslope;
        }

        // shoot a thing
        let mo = (*r#in).thing;

        SYS_ASSERT!(!mo.is_null());

        if mo == aim_I.source {
            return true; // can't shoot self
        }

        if (*mo).flags & MF_SHOOTABLE == 0 {
            return true; // has to be able to be shot
        }

        if (*mo).hyperflags & HF_NO_AUTOAIM != 0 {
            return true; // never should be aimed at
        }

        if !aim_I.source.is_null() && !aim_I.forced && (*aim_I.source).side & (*mo).side != 0 {
            return true; // don't aim at our good friend
        }

        // check angles to see if the thing can be aimed at
        let mut thingtopslope = ((*mo).z + (*mo).height - aim_I.start_z) / dist;

        if thingtopslope < aim_I.bottomslope {
            return true; // shot over the thing
        }

        let mut thingbottomslope = ((*mo).z - aim_I.start_z) / dist;

        if thingbottomslope > aim_I.topslope {
            return true; // shot under the thing
        }

        // this thing can be hit!
        if thingtopslope > aim_I.topslope {
            thingtopslope = aim_I.topslope;
        }

        if thingbottomslope < aim_I.bottomslope {
            thingbottomslope = aim_I.bottomslope;
        }

        aim_I.slope = (thingtopslope + thingbottomslope) / 2.0;
        aim_I.target = mo;

        false // don't go any farther
    }
}

/// Spawn bullet puff
unsafe fn spawn_shoot_puff(x: f32, y: f32, z: f32) {
    // SAFETY: see above
    unsafe {
        if !shoot_I.puff.is_null() {
            P_SpawnPuff(x, y, z, shoot_I.puff, shoot_I.angle.wrapping_add(ANG180));
        }
    }
}

/// Returns true if successfully passed gap
unsafe fn ShootCheckGap(
    z: f32,
    f_h: f32,
    floor: *const surface_t,
    c_h: f32,
    ceil: *const surface_t,
) -> bool {
    // SAFETY: see above
    unsafe {
        // perfectly horizontal shots cannot hit planes
        if shoot_I.slope == 0.0 {
            return true;
        }

        let (height, surface) = if shoot_I.prev_z > f_h && z < f_h {
            // hit the floor
            (f_h, floor)
        } else if shoot_I.prev_z < c_h && z > c_h {
            // hit the ceiling
            (c_h, ceil)
        } else {
            return true;
        };

        // don't shoot the sky!
        if IS_SKY(surface) {
            return false;
        }

        let frac = (height - shoot_I.start_z) / (shoot_I.slope * shoot_I.range);

        let x = trace.x + trace.dx * frac;
        let y = trace.y + trace.dy * frac;

        let z = if z < shoot_I.prev_z {
            height + 2.0
        } else {
            height - 2.0
        };

        // Spawn bullet puff
        spawn_shoot_puff(x, y, z);

        // don't go any farther
        false
    }
}

unsafe extern "C" fn PTR_ShootTraverse(r#in: *mut intercept_t, _dataptr: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        let in_frac = (*r#in).frac;
        let mut dist = shoot_I.range * in_frac;

        if dist < 0.1 {
            dist = 0.1;
        }

        // Intercept is a line?
        let ld = (*r#in).line;
        if !ld.is_null() {
            return shoot_line(ld, in_frac);
        }

        // shoot a thing
        let mo = (*r#in).thing;

        SYS_ASSERT!(!mo.is_null());

        // don't shoot self
        if mo == shoot_I.source {
            return true;
        }

        // got to able to shoot it
        if (*mo).flags & MF_SHOOTABLE == 0 && (*mo).extendedflags & EF_BLOCKSHOTS == 0 {
            return true;
        }

        // check angles to see if the thing can be aimed at
        let thingtopslope = ((*mo).z + (*mo).height - shoot_I.start_z) / dist;

        // shot over the thing ?
        if thingtopslope < shoot_I.slope {
            return true;
        }

        let thingbottomslope = ((*mo).z - shoot_I.start_z) / dist;

        // shot under the thing ?
        if thingbottomslope > shoot_I.slope {
            return true;
        }

        // hit thing
        // position a bit closer
        let frac = in_frac - 10.0 / shoot_I.range;

        let x = trace.x + trace.dx * frac;
        let y = trace.y + trace.dy * frac;
        let z = shoot_I.start_z + frac * shoot_I.slope * shoot_I.range;

        // Spawn bullet puffs or blood spots,
        // depending on target type.

        let mut use_puff = (*mo).flags & MF_SHOOTABLE == 0 || (*mo).flags & MF_NOBLOOD != 0;

        if (*mo).flags & MF_SHOOTABLE != 0 {
            let what =
                P_BulletContact(shoot_I.source, mo, shoot_I.damage, shoot_I.damtype, x, y, z);

            // bullets pass through
            if what < 0 {
                return true;
            }

            if what == 0 {
                use_puff = true;
            }
        }

        if !use_puff {
            P_SpawnBlood(x, y, z, shoot_I.damage, shoot_I.angle, (*(*mo).info).blood);
        } else {
            spawn_shoot_puff(x, y, z);
        }

        // don't go any farther
        false
    }
}

/// The shot reaches a line.  A part of `PTR_ShootTraverse` in C++.
unsafe fn shoot_line(ld: *mut line_t, frac: f32) -> bool {
    // SAFETY: see above
    unsafe {
        // determine coordinates of intersect
        let mut x = trace.x + trace.dx * frac;
        let mut y = trace.y + trace.dy * frac;
        let z = shoot_I.start_z + frac * shoot_I.slope * shoot_I.range;

        let sidenum = PointOnLineSide(trace.x, trace.y, ld);
        let side = (*ld).side[sidenum as usize];

        // Line is a special, Cause action....
        // -AJA- honour the NO_TRIGGER_LINES attack special too
        if !(*ld).special.is_null()
            && (shoot_I.source.is_null()
                || (*shoot_I.source).currentattack.is_null()
                || (*(*shoot_I.source).currentattack).flags & AF_NoTriggerLines == 0)
        {
            P_ShootSpecialLine(ld, sidenum, shoot_I.source);
        }

        // check if shot has hit a floor or ceiling...
        if !side.is_null() {
            let sector = (*side).sector;

            let mut floor_s = &raw const (*sector).floor;
            let mut floor_h = (*sector).f_h;

            // FIXME: must go in correct order
            let mut ef = (*sector).bottom_ef;
            while !ef.is_null() {
                if !ShootCheckGap(z, floor_h, floor_s, (*ef).bottom_h, (*ef).bottom) {
                    return false;
                }

                floor_s = (*ef).top;
                floor_h = (*ef).top_h;

                ef = (*ef).higher;
            }

            if !ShootCheckGap(
                z,
                floor_h,
                floor_s,
                (*sector).c_h,
                &raw const (*sector).ceil,
            ) {
                return false;
            }
        }

        // shot doesn't go through a one-sided line, since one sided lines
        // do not have a sector on the other side.

        if (*ld).flags & MLF_TwoSided != 0 && (*ld).gap_num > 0 && (*ld).flags & MLF_ShootBlock == 0
        {
            SYS_ASSERT!(!(*ld).backsector.is_null());

            // check all line gaps
            for i in 0..(*ld).gap_num {
                let gap = *(*ld).gaps.add(i as usize);

                if gap.f <= z && z <= gap.c {
                    shoot_I.prev_z = z;
                    return true;
                }
            }
        }

        // check if bullet hit a sky hack line...
        let front = (*ld).frontsector;
        let back = (*ld).backsector;

        if !front.is_null() && !back.is_null() {
            let between = |a: f32, b: f32| a.min(b) <= z && z <= a.max(b);

            if IS_SKY(&raw const (*front).ceil)
                && IS_SKY(&raw const (*back).ceil)
                && between((*front).c_h, (*back).c_h)
            {
                return false;
            }

            if IS_SKY(&raw const (*front).floor)
                && IS_SKY(&raw const (*back).floor)
                && between((*front).f_h, (*back).f_h)
            {
                return false;
            }
        }

        // position puff off the wall
        x -= trace.dx * 6.0 / shoot_I.range;
        y -= trace.dy * 6.0 / shoot_I.range;

        // Spawn bullet puffs.
        spawn_shoot_puff(x, y, z);

        // don't go any farther
        false
    }
}

/// The highest and lowest slope at which an object can aim.
unsafe fn aim_slopes(mo: *const mobj_t) -> (f32, f32) {
    // SAFETY: see above
    unsafe {
        if (*mo).player.is_null() {
            return (100.0 / 160.0, -100.0 / 160.0);
        }

        let vertslope = M_Tan((*mo).vertangle);

        (
            (vertslope * 256.0 + 100.0) / 160.0,
            (vertslope * 256.0 - 100.0) / 160.0,
        )
    }
}

/// # Safety
///
/// The level must be loaded, and the object must exist.  `slope` can be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_AimLineAttack(
    t1: *mut mobj_t,
    angle: angle_t,
    distance: f32,
    slope: *mut f32,
) -> *mut mobj_t {
    // SAFETY: see above
    unsafe {
        let x2 = (*t1).x + distance * M_Cos(angle);
        let y2 = (*t1).y + distance * M_Sin(angle);

        let (topslope, bottomslope) = aim_slopes(t1);

        aim_I = shoot_trav_info_t {
            source: t1,
            range: distance,
            start_z: shot_height(t1),
            angle,
            topslope,
            bottomslope,
            ..NO_SHOT
        };

        P_PathTraverse(
            (*t1).x,
            (*t1).y,
            x2,
            y2,
            PT_ADDLINES | PT_ADDTHINGS,
            PTR_AimTraverse,
            ptr::null_mut(),
        );

        if !slope.is_null() {
            *slope = aim_I.slope;
        }

        aim_I.target
    }
}

/// Note: Damtype can be NULL.
///
/// # Safety
///
/// The level must be loaded, and the object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_LineAttack(
    t1: *mut mobj_t,
    angle: angle_t,
    distance: f32,
    slope: f32,
    damage: f32,
    damtype: *const damage_c,
    puff: *const mobjtype_c,
) {
    // SAFETY: see above
    unsafe {
        let x2 = (*t1).x + distance * M_Cos(angle);
        let y2 = (*t1).y + distance * M_Sin(angle);

        let start_z = shot_height(t1);

        shoot_I = shoot_trav_info_t {
            source: t1,
            range: distance,
            start_z,
            angle,
            slope,
            damage,
            damtype,
            prev_z: start_z,
            puff,
            ..NO_SHOT
        };

        P_PathTraverse(
            (*t1).x,
            (*t1).y,
            x2,
            y2,
            PT_ADDLINES | PT_ADDTHINGS,
            PTR_ShootTraverse,
            ptr::null_mut(),
        );
    }
}

/// Compute destination for projectiles, allowing for targets that
/// don't exist (e.g. since we have autoaim disabled).
///
/// -AJA- 2005/02/07: Rewrote the DUMMYMOBJ stuff.
///
/// # Safety
///
/// The source must exist.  The target can be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_TargetTheory(
    source: *mut mobj_t,
    target: *mut mobj_t,
    x: *mut f32,
    y: *mut f32,
    z: *mut f32,
) {
    // SAFETY: see above
    unsafe {
        if !target.is_null() {
            *x = (*target).x;
            *y = (*target).y;
            *z = MO_MIDZ(target);
        } else {
            let start_z = shot_height(source);

            *x = (*source).x + MISSILERANGE * M_Cos((*source).angle);
            *y = (*source).y + MISSILERANGE * M_Sin((*source).angle);
            *z = start_z + MISSILERANGE * M_Tan((*source).vertangle);
        }
    }
}

/// Returns a moving object for a target.  Will search for a mobj
/// to lock onto.  Returns NULL if nothing could be locked onto.
///
/// -ACB- 1998/09/01
/// -AJA- 1999/08/08: Added `force_aim' to fix chainsaw.
unsafe fn DoMapTargetAutoAim(
    source: *mut mobj_t,
    angle: angle_t,
    distance: f32,
    force_aim: bool,
) -> *mut mobj_t {
    // SAFETY: see above
    unsafe {
        let is_player = !(*source).player.is_null();

        // -KM- 1999/01/31 Autoaim is an option.
        if is_player && level_flags.autoaim == AA_OFF && !force_aim {
            return ptr::null_mut();
        }

        let x2 = (*source).x + distance * M_Cos(angle);
        let y2 = (*source).y + distance * M_Sin(angle);

        let (topslope, bottomslope) = aim_slopes(source);

        aim_I = shoot_trav_info_t {
            source,
            range: distance,
            start_z: shot_height(source),
            topslope,
            bottomslope,
            forced: force_aim,
            ..NO_SHOT
        };

        P_PathTraverse(
            (*source).x,
            (*source).y,
            x2,
            y2,
            PT_ADDLINES | PT_ADDTHINGS,
            PTR_AimTraverse,
            ptr::null_mut(),
        );

        let target = aim_I.target;

        if target.is_null() {
            return ptr::null_mut();
        }

        // -KM- 1999/01/31 Look at the thing you aimed at.  Is sometimes
        //   useful, sometimes annoying :-)
        if is_player && level_flags.autoaim == AA_MLOOK {
            let slope = P_ApproxSlope(
                (*source).x - (*target).x,
                (*source).y - (*target).y,
                (*target).z - (*source).z,
            );

            (*source).vertangle = M_ATan(slope.clamp(-1.0, 1.0));
        }

        target
    }
}

/// # Safety
///
/// The level must be loaded, and the object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_MapTargetAutoAim(
    source: *mut mobj_t,
    angle: angle_t,
    distance: f32,
    force_aim: bool,
) -> *mut mobj_t {
    // SAFETY: see above
    unsafe {
        let target = DoMapTargetAutoAim(source, angle, distance, force_aim);

        // If that is a miss, aim slightly to the left or right
        if target.is_null() {
            let mut diff: angle_t = ANG180 / 32;

            if leveltime & 1 != 0 {
                diff = diff.wrapping_neg();
            }

            for angle in [angle.wrapping_add(diff), angle.wrapping_sub(diff)] {
                let T2 = DoMapTargetAutoAim(source, angle, distance, force_aim);
                if !T2.is_null() {
                    return T2;
                }
            }
        }

        target
    }
}

//
// USE LINES
//
static mut usething: *mut mobj_t = ptr::null_mut();
static mut use_lower: f32 = 0.0;
static mut use_upper: f32 = 0.0;

unsafe extern "C" fn PTR_UseTraverse(r#in: *mut intercept_t, _dataptr: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        // intercept is a thing ?
        let mo = (*r#in).thing;
        if !mo.is_null() {
            // not a usable thing ?
            if (*mo).extendedflags & EF_USABLE == 0 || (*(*mo).info).touch_state == S_NULL {
                return true;
            }

            // don't go any farther if the thing was usable
            return !P_UseThing(usething, mo, use_lower, use_upper);
        }

        let ld = (*r#in).line;

        SYS_ASSERT!(!ld.is_null());

        let sidenum = PointOnLineSide((*usething).x, (*usething).y, ld);
        let sidenum = if sidenum == 1 { 1 } else { 0 };

        let side = (*ld).side[sidenum as usize];

        // update open vertical range (extrafloors are NOT checked)
        if !side.is_null() {
            use_lower = use_lower.max((*(*side).sector).f_h);
            use_upper = use_upper.min((*(*side).sector).c_h);
        }

        if (*ld).special.is_null()
            || (*(*ld).special).r#type == line_shootable
            || (*(*ld).special).r#type == line_walkable
        {
            if (*ld).gap_num == 0 || use_upper <= use_lower {
                // can't use through a wall
                S_StartFX(
                    (*(*usething).info).noway_sound,
                    P_MobjGetSfxCategory(usething),
                    usething.cast(),
                    0,
                );
                return false;
            }

            // not a special line, but keep checking
            return true;
        }

        P_UseSpecialLine(usething, ld, sidenum, use_lower, use_upper);

        // can't use more than one special line in a row
        // -AJA- 1999/09/25: ...unless the line has the PASSTHRU flag
        //       (Boom compatibility).

        (*ld).flags & MLF_PassThru != 0
    }
}

/// Looks for special lines in front of the player to activate.
///
/// # Safety
///
/// The level must be loaded, and the player must have an object.
pub unsafe fn P_UseLines(player: *mut player_t) {
    // SAFETY: see above
    unsafe {
        let mo = (*player).mo;

        usething = mo;
        use_lower = -f32::MAX;
        use_upper = f32::MAX;

        let angle = (*mo).angle;

        let x1 = (*mo).x;
        let y1 = (*mo).y;
        let x2 = x1 + USERANGE * M_Cos(angle);
        let y2 = y1 + USERANGE * M_Sin(angle);

        P_PathTraverse(
            x1,
            y1,
            x2,
            y2,
            PT_ADDLINES | PT_ADDTHINGS,
            PTR_UseTraverse,
            ptr::null_mut(),
        );
    }
}

//
// RADIUS ATTACK
//

struct rds_atk_info_t {
    range: f32,
    spot: *mut mobj_t,
    source: *mut mobj_t,
    damage: f32,
    damtype: *const damage_c,
    thrust: bool,
    use_3d: bool,
}

static mut bomb_I: rds_atk_info_t = rds_atk_info_t {
    range: 0.0,
    spot: ptr::null_mut(),
    source: ptr::null_mut(),
    damage: 0.0,
    damtype: ptr::null(),
    thrust: false,
    use_3d: false,
};

/// "bombsource" is the creature that caused the explosion at "bombspot".
///
/// -ACB- 1998/07/15 New procedure that differs for RadiusAttack -
///                  it checks Height, therefore it is a sphere attack.
///
/// -KM-  1998/11/25 Fixed.  Added z movement for rocket jumping.
unsafe extern "C" fn PIT_RadiusAttack(thing: *mut mobj_t, _data: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        // ignore the bomb spot itself
        if thing == bomb_I.spot {
            return true;
        }

        if (*thing).flags & MF_SHOOTABLE == 0 {
            return true;
        }

        if (*thing).hyperflags & HF_SIDEIMMUNE != 0
            && !bomb_I.source.is_null()
            && (*thing).side & (*bomb_I.source).side != 0
        {
            return true;
        }

        //
        // Boss types take no damage from concussion.
        // -ACB- 1998/06/14 Changed enum reference to extended flag check.
        //
        if (*(*thing).info).extendedflags & EF_EXPLODEIMMUNE != 0 {
            return true;
        }

        // -KM- 1999/01/31 Use thing->height/2
        let dx = ((*thing).x - (*bomb_I.spot).x).abs();
        let dy = ((*thing).y - (*bomb_I.spot).y).abs();
        let dz = (MO_MIDZ(thing) - MO_MIDZ(bomb_I.spot)).abs();

        // dist is the distance to the *edge* of the thing
        let mut dist = dx.max(dy) - (*thing).radius;

        if bomb_I.use_3d {
            dist = dist.max(dz - (*thing).height / 2.0);
        }

        if dist < 0.0 {
            dist = 0.0;
        }

        if dist >= bomb_I.range {
            return true; // out of range
        }

        // recompute dist to be in range 0.0 (far away) to 1.0 (close)
        SYS_ASSERT!(bomb_I.range > 0.0);
        dist = (bomb_I.range - dist) / bomb_I.range;

        if P_CheckSight(bomb_I.spot, thing) {
            if bomb_I.thrust {
                P_ThrustMobj(thing, bomb_I.spot, bomb_I.damage * dist);
            } else {
                P_DamageMobj(
                    thing,
                    bomb_I.spot,
                    bomb_I.source,
                    bomb_I.damage * dist,
                    bomb_I.damtype,
                    false,
                );
            }
        }

        true
    }
}

/// Source is the creature that caused the explosion at spot.
///
/// Note: Damtype can be NULL.
///
/// # Safety
///
/// The level must be loaded, and the objects must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RadiusAttack(
    spot: *mut mobj_t,
    source: *mut mobj_t,
    radius: f32,
    damage: f32,
    damtype: *const damage_c,
    thrust_only: bool,
) {
    // SAFETY: see above
    unsafe {
        bomb_I = rds_atk_info_t {
            range: radius,
            spot,
            source,
            damage,
            damtype,
            thrust: thrust_only,
            use_3d: level_flags.true3dgameplay,
        };

        //
        // -ACB- 1998/07/15 This normally does damage to everything within
        //                  a radius regards of height, however true 3D uses
        //                  a sphere attack, which checks height.
        //
        let r = radius;

        P_BlockThingsIterator(
            (*spot).x - r,
            (*spot).y - r,
            (*spot).x + r,
            (*spot).y + r,
            PIT_RadiusAttack,
            ptr::null_mut(),
        );
    }
}

//
//  SECTOR HEIGHT CHANGING
//

static mut nofit: bool = false;
static mut crush_damage: c_int = 0;

/// Always returns true in C++.
unsafe fn PIT_ChangeSector(thing: *mut mobj_t, widening: bool) {
    // SAFETY: see above
    unsafe {
        if P_ThingHeightClip(thing) {
            // keep checking
            return;
        }

        // dropped items get removed by a falling ceiling
        if (*thing).flags & MF_DROPPED != 0 {
            P_RemoveMobj(thing);
            return;
        }

        // crunch bodies to giblets
        if (*thing).health <= 0.0 {
            if (*(*thing).info).gib_state != S_NULL && (*thing).extendedflags & EF_GIBBED == 0 {
                (*thing).extendedflags |= EF_GIBBED;
                P_SetMobjStateDeferred(thing, (*(*thing).info).gib_state, 0);
            }

            if !(*thing).player.is_null() {
                if !widening {
                    nofit = true;
                }

                return;
            }

            // just been crushed, isn't solid.
            (*thing).flags &= !MF_SOLID;

            (*thing).height = 0.0;
            (*thing).radius = 0.0;

            return;
        }

        // if thing is not shootable, can't be crushed
        if (*thing).flags & MF_SHOOTABLE == 0 || (*thing).flags & MF_NOCLIP != 0 {
            return;
        }

        // -AJA- 2003/12/02: if the space is widening, we don't care if something
        //       doesn't fit (before the move it also didn't fit !).  This is a
        //       fix for the "MAP06 ceiling not opening" bug.

        if !widening {
            nofit = true;
        }

        if crush_damage > 0 && leveltime % 4 == 0 {
            P_DamageMobj(
                thing,
                ptr::null_mut(),
                ptr::null_mut(),
                crush_damage as f32,
                ptr::null(),
                false,
            );

            // spray blood in a random direction
            let mo = P_MobjCreateObject(
                (*thing).x,
                (*thing).y,
                MO_MIDZ(thing),
                (*(*thing).info).blood,
            );

            (*mo).mom.x = (M_Random() - 128) as f32 / 4.0;
            (*mo).mom.y = (M_Random() - 128) as f32 / 4.0;
        }

        // keep checking (crush other things)
    }
}

/// Checks all things in the given sector which is changing height.
/// The original space is in f_h..c_h, and the f_dh, c_dh parameters
/// give the amount the floor/ceiling is moving.
///
/// Things will be moved vertically if they need to.  When
/// "crush_damage" is non-zero, things that no longer fit will be crushed
/// (and will also set the "nofit" variable).
///
/// NOTE: the heights (f_h, c_h) currently broken.
///
/// C++ passes those heights, but its code which used them was turned off: it ignored
/// things that are not in the space (e.g. in another extrafloor).  Rust leaves them
/// out.
unsafe fn ChangeSectorHeights(sec: *mut sector_t, f_dh: f32, c_dh: f32) {
    // SAFETY: see above
    unsafe {
        let widening = f_dh <= 0.0 && c_dh >= 0.0;

        let mut tn = (*sec).touch_things;
        while !tn.is_null() {
            // allow for thing removal
            let next = (*tn).sec_next;

            let mo = (*tn).mo;
            SYS_ASSERT!(!mo.is_null());

            PIT_ChangeSector(mo, widening);

            tn = next;
        }
    }
}

/// The height of what is above an extrafloor.
unsafe fn height_above(ef: *const extrafloor_t) -> f32 {
    // SAFETY: see above
    unsafe {
        if (*ef).higher.is_null() {
            (*(*ef).sector).c_h
        } else {
            (*(*ef).higher).bottom_h
        }
    }
}

/// The height of what is below an extrafloor.
unsafe fn height_below(ef: *const extrafloor_t) -> f32 {
    // SAFETY: see above
    unsafe {
        if (*ef).lower.is_null() {
            (*(*ef).sector).f_h
        } else {
            (*(*ef).lower).top_h
        }
    }
}

/// Checks if the sector (and any attached extrafloors) can be moved.
/// Only checks againgst hitting other solid floors, things are NOT
/// considered here.  Returns true if OK, otherwise false.
///
/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_CheckSolidSectorMove(
    sec: *mut sector_t,
    is_ceiling: bool,
    dh: f32,
) -> bool {
    // SAFETY: see above
    unsafe {
        if dh == 0.0 {
            return true;
        }

        //
        // first check real sector
        //

        if is_ceiling
            && dh < 0.0
            && !(*sec).top_ef.is_null()
            && (*sec).c_h - dh < (*(*sec).top_ef).top_h
        {
            return false;
        }

        if !is_ceiling
            && dh > 0.0
            && !(*sec).bottom_ef.is_null()
            && (*sec).f_h + dh > (*(*sec).bottom_ef).bottom_h
        {
            return false;
        }

        // don't allow a dummy sector to go FUBAR
        if !(*sec).control_floors.is_null() {
            if is_ceiling && (*sec).c_h + dh < (*sec).f_h {
                return false;
            }

            if !is_ceiling && (*sec).f_h + dh > (*sec).c_h {
                return false;
            }
        }

        //
        // second, check attached extrafloors
        //

        let mut ef = (*sec).control_floors;
        while !ef.is_null() {
            if extrafloor_blocks(ef, is_ceiling, dh) {
                return false;
            }
            ef = (*ef).ctrl_next;
        }

        true
    }
}

/// Does something stop this extrafloor from moving?  A part of
/// `P_CheckSolidSectorMove` in C++.
unsafe fn extrafloor_blocks(ef: *const extrafloor_t, is_ceiling: bool, dh: f32) -> bool {
    // SAFETY: see above
    unsafe {
        let r#type = (*(*ef).ef_info).r#type;

        // liquids can go anywhere, anytime
        if r#type & EXFL_Liquid != 0 {
            return false;
        }

        let thick = r#type & EXFL_Thick != 0;

        match (is_ceiling, thick) {
            // moving a thin extrafloor ?
            (false, false) => {
                let new_h = (*ef).top_h + dh;

                (dh > 0.0 && new_h > height_above(ef)) || (dh < 0.0 && new_h < height_below(ef))
            }

            // moving the top of a thick extrafloor ?
            (true, true) => {
                let new_h = (*ef).top_h + dh;

                (dh < 0.0 && new_h < (*ef).bottom_h) || (dh > 0.0 && new_h > height_above(ef))
            }

            // moving the bottom of a thick extrafloor ?
            (false, true) => {
                let new_h = (*ef).bottom_h + dh;

                (dh > 0.0 && new_h > (*ef).top_h) || (dh < 0.0 && new_h < height_below(ef))
            }

            (true, false) => false,
        }
    }
}

/// Moves the sector and any attached extrafloors.  You MUST call
/// P_CheckSolidSectorMove() first to check if move is possible.
///
/// Things are checked here, and will be moved if they overlap the
/// move.  If they no longer fit and the "crush" parameter is non-zero,
/// they will take damage.  Returns true if at least one thing no
/// longers fits, otherwise false.
///
/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SolidSectorMove(
    sec: *mut sector_t,
    is_ceiling: bool,
    dh: f32,
    crush: c_int,
    nocarething: bool,
) -> bool {
    // SAFETY: see above
    unsafe {
        if dh == 0.0 {
            return false;
        }

        nofit = false;
        crush_damage = crush;

        //
        // first update real sector
        //

        if is_ceiling {
            (*sec).c_h += dh;
        } else {
            (*sec).f_h += dh;
        }

        P_RecomputeGapsAroundSector(sec);
        P_FloodExtraFloors(sec);

        if !nocarething {
            if is_ceiling {
                ChangeSectorHeights(sec, 0.0, dh);
            } else {
                ChangeSectorHeights(sec, dh, 0.0);
            }
        }

        //
        // second, update attached extrafloors
        //

        let mut ef = (*sec).control_floors;
        while !ef.is_null() {
            if (*(*ef).ef_info).r#type & EXFL_Thick != 0 {
                (*ef).top_h = (*sec).c_h;
                (*ef).bottom_h = (*sec).f_h;
            } else {
                (*ef).bottom_h = (*sec).f_h;
                (*ef).top_h = (*sec).f_h;
            }

            P_RecomputeGapsAroundSector((*ef).sector);
            P_FloodExtraFloors((*ef).sector);

            ef = (*ef).ctrl_next;
        }

        if !nocarething {
            let mut ef = (*sec).control_floors;
            while !ef.is_null() {
                let r#type = (*(*ef).ef_info).r#type;

                // liquids can go anywhere, anytime
                if r#type & EXFL_Liquid == 0 {
                    let thick = r#type & EXFL_Thick != 0;

                    match (is_ceiling, thick) {
                        // moving a thin extrafloor ?
                        (false, false) => {
                            if dh > 0.0 {
                                ChangeSectorHeights((*ef).sector, dh, 0.0);
                            } else if dh < 0.0 {
                                ChangeSectorHeights((*ef).sector, 0.0, dh);
                            }
                        }

                        // moving the top of a thick extrafloor ?
                        (true, true) => ChangeSectorHeights((*ef).sector, dh, 0.0),

                        // moving the bottom of a thick extrafloor ?
                        (false, true) => ChangeSectorHeights((*ef).sector, 0.0, dh),

                        (true, false) => {}
                    }
                }

                ef = (*ef).ctrl_next;
            }
        }

        nofit
    }
}

/// Re-adjust things in the sector when something changes size.  The
/// object must be currently linked into the map.
///
/// # Safety
///
/// The level must be loaded, and the object must exist.
pub unsafe fn P_ChangeThingSize(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let sec = (*(*mo).subsector).sector;

        let mut tn = (*sec).touch_things;
        while !tn.is_null() {
            let next = (*tn).sec_next;

            SYS_ASSERT!(!(*tn).mo.is_null());

            P_ThingHeightClip((*tn).mo);

            tn = next;
        }
    }
}

static mut corpsehit: *mut mobj_t = ptr::null_mut();
static mut raiserobj: *mut mobj_t = ptr::null_mut();
static mut raisertryx: f32 = 0.0;
static mut raisertryy: f32 = 0.0;

/// Detect a corpse that could be raised.
///
/// Based upon PIT_VileCheck: checks for any corpse within thing's radius.
///
/// -ACB- 1998/08/22
unsafe extern "C" fn PIT_CorpseCheck(thing: *mut mobj_t, _data: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        let info = (*thing).info;

        if (*thing).flags & MF_CORPSE == 0 {
            return true; // not a corpse
        }

        if (*thing).tics != -1 {
            return true; // not lying still yet
        }

        if (*info).raise_state == S_NULL {
            return true; // monster doesn't have a raise state
        }

        // -KM- 1998/12/21 Monster can't be resurrected.
        if (*info).extendedflags & EF_NORESURRECT != 0 {
            return true;
        }

        // -ACB- 1998/08/06 Use raiserobj for radius info
        let maxdist = (*info).radius + (*raiserobj).radius;

        if ((*thing).x - raisertryx).abs() > maxdist || ((*thing).y - raisertryy).abs() > maxdist {
            return true; // not actually touching
        }

        // -AJA- don't raise corpses blocked by extrafloors
        if !P_CheckSightApproxVert(raiserobj, thing) {
            return true;
        }

        // -AJA- don't raise players unless on their side
        if !(*thing).player.is_null() && (*(*raiserobj).info).side & (*info).side == 0 {
            return true;
        }

        let oldradius = (*thing).radius;
        let oldheight = (*thing).height;
        let oldflags = (*thing).flags;

        // -ACB- 1998/08/22 Check making sure with have the correct radius & height.
        (*thing).radius = (*info).radius;
        (*thing).height = (*info).height;

        // Should it be solid?
        if (*info).flags & MF_SOLID != 0 {
            (*thing).flags |= MF_SOLID;
        }

        let check = P_CheckAbsPosition(thing, (*thing).x, (*thing).y, (*thing).z);

        // -ACB- 1998/08/22 Restore radius & height: we are only checking.
        (*thing).radius = oldradius;
        (*thing).height = oldheight;
        (*thing).flags = oldflags;

        // got one, so stop checking
        if !check {
            return true; // doesn't fit here
        }

        corpsehit = thing;
        (*corpsehit).mom.y = 0.0;
        (*corpsehit).mom.x = 0.0;
        false
    }
}

/// Used to detect corpses that have a raise state and therefore can be
/// raised. Arch-Viles (Raisers in-general) use this procedure to pick
/// their corpse. NULL is returned if no corpse is found, if one is
/// found it is returned.
///
/// -ACB- 1998/08/22
///
/// # Safety
///
/// The level must be loaded, and the object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_MapFindCorpse(thing: *mut mobj_t) -> *mut mobj_t {
    // SAFETY: see above
    unsafe {
        if (*thing).movedir != DI_NODIR {
            raiserobj = thing;

            // check for corpses to raise
            let (dx, dy) = direction_speed((*thing).movedir);
            raisertryx = (*thing).x + (*thing).speed * dx;
            raisertryy = (*thing).y + (*thing).speed * dy;

            if !P_BlockThingsIterator(
                raisertryx - RAISE_RADIUS,
                raisertryy - RAISE_RADIUS,
                raisertryx + RAISE_RADIUS,
                raisertryy + RAISE_RADIUS,
                PIT_CorpseCheck,
                ptr::null_mut(),
            ) {
                return corpsehit; // got one - return it
            }
        }

        ptr::null_mut()
    }
}

static mut crosser: bool = false;

// Moving Object x,y cordinates
// for object one and object two.

static mut mx1: f32 = 0.0;
static mut my1: f32 = 0.0;
static mut mx2: f32 = 0.0;
static mut my2: f32 = 0.0;

/// spawn object base
static mut mb2: f32 = 0.0;

/// spawn object top
static mut mt2: f32 = 0.0;

/// Used for checking that any movement between one set of coordinates does not cross
/// blocking lines. If the line is twosided and has no restrictions, the move is
/// allowed; the next check is to check the respective bounding boxes, see if any
/// contact is made and the check is made to see if the objects are on different
/// sides of the line.
///
/// -ACB- 1998/08/23
///
/// -AJA- 1999/09/30: Updated for extra floors.
unsafe extern "C" fn PIT_CheckBlockingLine(line: *mut line_t, _data: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        // if the result is the same, we haven't crossed the line.
        if PointOnLineSide(mx1, my1, line) == PointOnLineSide(mx2, my2, line) {
            return true;
        }

        // -KM- 1999/01/31 Save ceilingline for bounce.
        let blocking = if crosser {
            MLF_ShootBlock
        } else {
            MLF_Blocking | MLF_BlockMonsters
        };

        if (*line).flags & blocking != 0 {
            blockline = line;
            return false;
        }

        if (*line).flags & MLF_TwoSided == 0 || (*line).gap_num == 0 {
            blockline = line;
            return false;
        }

        for i in 0..(*line).gap_num {
            let gap = *(*line).gaps.add(i as usize);

            // gap with no restriction ?
            if gap.f <= mb2 && mt2 <= gap.c {
                return true;
            }
        }

        // stop checking, objects are on different sides of a blocking line
        blockline = line;
        false
    }
}

/// Checks for a blocking line between thing and the spawnthing coordinates
/// given. Return true if there is a line; crossable indicates whether or not
/// whether the MLF_BLOCKING & MLF_BLOCKMONSTERS should be ignored or not.
///
/// -ACB- 1998/08/23
///
/// # Safety
///
/// The level must be loaded, and the objects must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_MapCheckBlockingLine(
    thing: *mut mobj_t,
    spawnthing: *mut mobj_t,
) -> bool {
    // SAFETY: see above
    unsafe {
        mx1 = (*thing).x;
        my1 = (*thing).y;
        mx2 = (*spawnthing).x;
        my2 = (*spawnthing).y;
        mb2 = (*spawnthing).z;
        mt2 = (*spawnthing).z + (*spawnthing).height;

        crosser = (*spawnthing).extendedflags & EF_CROSSLINES != 0;

        blockline = ptr::null_mut();
        mobj_hit_sky = false;

        !P_BlockLinesIterator(
            mx1.min(mx2),
            my1.min(my2),
            mx1.max(mx2),
            my1.max(my2),
            PIT_CheckBlockingLine,
            ptr::null_mut(),
        )
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn P_MapInit() {
    SPECHIT.with_borrow_mut(Vec::clear);
}
