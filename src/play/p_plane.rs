//! EDGE Floor/Ceiling/Stair/Elevator Action Code
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_plane.cc`.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::cell::RefCell;
use std::ffi::{c_char, c_int};
use std::ptr;

use crate::bridge::I_Error;
use crate::play::constants::{
    DIRECTION_DOWN, DIRECTION_STASIS, DIRECTION_UP, DIRECTION_WAIT, INS_Flat, MLF_Blocking,
    MLF_TwoSided, SNCAT_Level, TICRATE,
};
use crate::play::cpp::{
    R_ComputeSkyHeights, S_StartFX, W_ImageLookup, bridge_setup_donut, bridge_sfx_looping, donut,
    skyflatimage,
};
use crate::play::ddf::line::{
    REF_Absolute, REF_CEILING, REF_Current, REF_LowestLoTexture, REF_MASK, REF_Surrounding,
    REF_Trigger, linetype_c, mov_Continuous, mov_Elevator, mov_MoveWaitReturn, mov_Plat,
    mov_Stairs, mov_Stop, mov_Toggle, movplanedef_c,
};
use crate::play::ddf::sfx_t;
use crate::play::opaque::image_c;
use crate::play::p_map::{P_CheckSolidSectorMove, P_SolidSectorMove};
use crate::play::p_maputl::{P_ComputeGaps, P_ThingsOnLine, slider_move_t};
use crate::play::p_mobj::mobj_t;
use crate::play::p_setup::sectors;
use crate::play::p_spec::{
    P_FindRaiseToTexture, P_FindSurroundingHeight, P_GetNextSector, P_GetSector, P_GetSide,
    P_SectorChangeSpecial, P_TwoSided,
};
use crate::play::p_tick::leveltime;
use crate::play::r_defs::{line_t, position_c, sector_t};
use crate::play::r_misc::{R_PointToDist, validcount};
use crate::play::{SYS_ASSERT, layout};
use crate::random::P_Random;

/// A floor or ceiling which moves, from `cpp/src/p_spec.h`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct plane_move_t {
    pub r#type: *const movplanedef_c,
    pub sector: *mut sector_t,

    pub is_ceiling: bool,
    pub is_elevator: bool,

    pub startheight: f32,
    pub destheight: f32,
    pub elev_height: f32,
    pub speed: f32,
    /// damage, or 0 for no crushing
    pub crush: c_int,

    /// 1 = up, 0 = waiting at top, -1 = down
    pub direction: c_int,
    pub olddirection: c_int,

    pub tag: c_int,

    /// tics to wait when fully open
    pub waited: c_int,

    pub sfxstarted: bool,

    pub newspecial: c_int,
    pub new_image: *const image_c,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout.cc.
layout!(plane_move_t: 72 {
    r#type: 0,
    sector: 8,
    is_ceiling: 16,
    is_elevator: 17,
    startheight: 20,
    destheight: 24,
    elev_height: 28,
    speed: 32,
    crush: 36,
    direction: 40,
    olddirection: 44,
    tag: 48,
    waited: 52,
    sfxstarted: 56,
    newspecial: 60,
    new_image: 64,
});

#[derive(Clone, Copy, PartialEq, Eq)]
enum move_result_e {
    RES_Ok,
    RES_Crushed,
    RES_PastDest,
    RES_Impossible,
}
use move_result_e::{RES_Crushed, RES_Impossible, RES_Ok, RES_PastDest};

thread_local! {
    /// Only the main thread plays.  C++ has pointers to the elements, so each
    /// one has its own memory, from `Box::into_raw`.
    ///
    /// The lists are never borrowed while something moves: a move can hurt
    /// things and change sectors.
    static active_planes: RefCell<Vec<*mut plane_move_t>> = const { RefCell::new(Vec::new()) };
    static active_sliders: RefCell<Vec<*mut slider_move_t>> = const { RefCell::new(Vec::new()) };
}

// -AJA- Perhaps using a pointer to `plane_info_t' would be better
//       than f**king about with the floorOrCeiling stuff all the
//       time.

// All unsafe functions below have the same condition, unless they say more.
//
// # Safety
//
// The level must be loaded, and all pointers must be valid.

unsafe fn HEIGHT(sec: *const sector_t, is_ceiling: bool) -> f32 {
    // SAFETY: see above
    unsafe { if is_ceiling { (*sec).c_h } else { (*sec).f_h } }
}

unsafe fn SECPIC(
    sec: *mut sector_t,
    is_ceiling: bool,
    new_image: *const image_c,
) -> *const image_c {
    // SAFETY: see above
    unsafe {
        if !new_image.is_null() {
            if is_ceiling {
                (*sec).ceil.image = new_image;
            } else {
                (*sec).floor.image = new_image;
            }

            if new_image == skyflatimage {
                R_ComputeSkyHeights();
            }
        }

        if is_ceiling {
            (*sec).ceil.image
        } else {
            (*sec).floor.image
        }
    }
}

/// Finds a sector height, using the reference provided; will select
/// the approriate method of obtaining this value, if it cannot
/// get it directly.
///
/// -KM-  1998/09/01 Wrote Procedure.
/// -ACB- 1998/09/06 Remarked and Reformatted.
/// -ACB- 2001/02/04 Move to p_plane.c
unsafe fn GetSecHeightReference(r#ref: c_int, sec: *mut sector_t, model: *mut sector_t) -> f32 {
    let is_ceiling = r#ref & REF_CEILING != 0;

    // SAFETY: see above
    unsafe {
        match r#ref & REF_MASK {
            REF_Absolute => 0.0,

            REF_Trigger => {
                if !model.is_null() {
                    HEIGHT(model, is_ceiling)
                } else {
                    0.0 // ick!
                }
            }

            REF_Current => HEIGHT(sec, is_ceiling),

            REF_Surrounding => P_FindSurroundingHeight(r#ref, sec),

            REF_LowestLoTexture => P_FindRaiseToTexture(sec),

            _ => I_Error(&format!(
                "GetSecHeightReference: undefined reference {}\n",
                r#ref
            )),
        }
    }
}

const RELOOP_TICKS: c_int = 6;

unsafe fn MakeMovingSound(started_var: *mut bool, sfx: *mut sfx_t, pos: *mut position_c) {
    // SAFETY: see above
    unsafe {
        if sfx.is_null() || (*sfx).num < 1 {
            return;
        }

        // looping sounds need to be "pumped" to keep looping.
        // The main one is STNMOV, which lasts a little over 0.25 seconds,
        // hence we need to pump it every 6 tics or so.

        if !*started_var
            || (bridge_sfx_looping((*sfx).sounds[0]) && (leveltime % RELOOP_TICKS) == 0)
        {
            S_StartFX(sfx, SNCAT_Level, pos, 0);

            *started_var = true;
        }
    }
}

fn P_AddActivePlane(pmov: *mut plane_move_t) {
    active_planes.with_borrow_mut(|planes| planes.push(pmov));
}

fn P_AddActiveSlider(smov: *mut slider_move_t) {
    active_sliders.with_borrow_mut(|sliders| sliders.push(smov));
}

/// C++ did not initialise the memory of a new plane.
fn new_plane_move() -> *mut plane_move_t {
    Box::into_raw(Box::new(plane_move_t {
        r#type: ptr::null(),
        sector: ptr::null_mut(),
        is_ceiling: false,
        is_elevator: false,
        startheight: 0.0,
        destheight: 0.0,
        elev_height: 0.0,
        speed: 0.0,
        crush: 0,
        direction: 0,
        olddirection: 0,
        tag: 0,
        waited: 0,
        sfxstarted: false,
        newspecial: 0,
        new_image: ptr::null(),
    }))
}

fn new_slider_move() -> *mut slider_move_t {
    Box::into_raw(Box::new(slider_move_t {
        info: ptr::null(),
        line: ptr::null_mut(),
        opening: 0.0,
        target: 0.0,
        line_len: 0.0,
        direction: 0,
        waited: 0,
        sfxstarted: false,
        final_open: false,
    }))
}

/// Adds an empty plane to the list, for savegames.
#[unsafe(no_mangle)]
pub extern "C" fn P_NewActivePlane() -> *mut plane_move_t {
    let pmov = new_plane_move();
    P_AddActivePlane(pmov);
    pmov
}

/// Adds an empty slider to the list, for savegames.
#[unsafe(no_mangle)]
pub extern "C" fn P_NewActiveSlider() -> *mut slider_move_t {
    let smov = new_slider_move();
    P_AddActiveSlider(smov);
    smov
}

/// The number of active planes, for savegames.
#[unsafe(no_mangle)]
pub extern "C" fn active_plane_count() -> c_int {
    active_planes.with_borrow(Vec::len) as c_int
}

/// The plane with this index, for savegames.  Null if there is none.
#[unsafe(no_mangle)]
pub extern "C" fn active_plane_at(index: c_int) -> *mut plane_move_t {
    active_planes.with_borrow(|planes| element(planes, index))
}

/// The number of active sliders, for savegames.
#[unsafe(no_mangle)]
pub extern "C" fn active_slider_count() -> c_int {
    active_sliders.with_borrow(Vec::len) as c_int
}

/// The slider with this index, for savegames.  Null if there is none.
#[unsafe(no_mangle)]
pub extern "C" fn active_slider_at(index: c_int) -> *mut slider_move_t {
    active_sliders.with_borrow(|sliders| element(sliders, index))
}

fn element<T>(list: &[*mut T], index: c_int) -> *mut T {
    usize::try_from(index)
        .ok()
        .and_then(|i| list.get(i).copied())
        .unwrap_or(ptr::null_mut())
}

/// -ACB- This is a clear-the-decks function: we don't care
/// with tyding up the loose ends inbetween removing active
/// parts - that is pointless since we are nuking the entire
/// thing. Hence the lack of call to P_RemoveActivePart() for
/// each individual part.
#[unsafe(no_mangle)]
pub extern "C" fn P_DestroyAllPlanes() {
    for pmov in active_planes.take() {
        // SAFETY: it comes from `Box::into_raw`, and is no longer in the list
        drop(unsafe { Box::from_raw(pmov) });
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn P_DestroyAllSliders() {
    for smov in active_sliders.take() {
        // SAFETY: it comes from `Box::into_raw`, and is no longer in the list
        drop(unsafe { Box::from_raw(smov) });
    }
}

//
// FLOORS
//

/// Move a plane (floor or ceiling) and check for crushing
///
/// Returns:
///    RES_Ok - the move was completely successful.
///
///    RES_Impossible - the move was not possible due to another solid
///    surface (e.g. an extrafloor) getting in the way.  The plane will
///    remain at its current height.
///
///    RES_PastDest - the destination height has been reached.  The
///    actual height in the sector may not be the target height, which
///    means some objects got in the way (whether crushed or not).
///
///    RES_Crushed - some objects got in the way.  When `crush'
///    parameter is non-zero, those object will have been crushed (take
///    damage) and the plane height will be the new height, otherwise
///    the plane height will remain at its current height.
unsafe fn AttemptMovePlane(
    sector: *mut sector_t,
    speed: f32,
    dest: f32,
    crush: c_int,
    is_ceiling: bool,
    direction: c_int,
) -> move_result_e {
    let mut speed = speed;
    let mut past = false;

    // SAFETY: see above
    unsafe {
        //
        // check whether we have gone past the destination height
        //
        if direction == DIRECTION_UP && HEIGHT(sector, is_ceiling) + speed > dest {
            past = true;
            speed = dest - HEIGHT(sector, is_ceiling);
        } else if direction == DIRECTION_DOWN && HEIGHT(sector, is_ceiling) - speed < dest {
            past = true;
            speed = HEIGHT(sector, is_ceiling) - dest;
        }

        if speed <= 0.0 {
            return RES_PastDest;
        }

        if direction == DIRECTION_DOWN {
            speed = -speed;
        }

        // check if even possible
        if !P_CheckSolidSectorMove(sector, is_ceiling, speed) {
            return RES_Impossible;
        }

        //
        // move the actual sector, including all things in it
        //
        let nofit = P_SolidSectorMove(sector, is_ceiling, speed, crush, false);

        if !nofit {
            return if past { RES_PastDest } else { RES_Ok };
        }

        // bugger, something got in our way !

        if crush == 0 {
            // undo the change
            P_SolidSectorMove(sector, is_ceiling, -speed, 0, false);
        }
    }

    if past { RES_PastDest } else { RES_Crushed }
}

unsafe fn AttemptMoveSector(
    sector: *mut sector_t,
    pmov: *mut plane_move_t,
    dest: f32,
    crush: c_int,
) -> move_result_e {
    // SAFETY: see above
    unsafe {
        if !(*pmov).is_elevator {
            return AttemptMovePlane(
                sector,
                (*pmov).speed,
                dest,
                crush,
                (*pmov).is_ceiling,
                (*pmov).direction,
            );
        }

        //-------------------//
        //   ELEVATOR MOVE   //
        //-------------------//

        if (*pmov).direction == DIRECTION_UP {
            AttemptMovePlane(
                sector,
                32768.0,
                ((*sector).f_h + (*pmov).speed).min(dest) + (*pmov).elev_height,
                0,
                true,
                DIRECTION_UP,
            );
        }

        let res = AttemptMovePlane(sector, (*pmov).speed, dest, crush, false, (*pmov).direction);

        if (*pmov).direction == DIRECTION_DOWN {
            AttemptMovePlane(
                sector,
                32768.0,
                (*sector).f_h + (*pmov).elev_height,
                0,
                true,
                DIRECTION_DOWN,
            );
        }

        res
    }
}

/// What happens when a plane arrives: the stop sound, and the new special and
/// image of the sector.  Part of `MovePlane`, where C++ had it twice.
unsafe fn plane_arrived(plane: *mut plane_move_t) {
    // SAFETY: see above
    unsafe {
        let sector = (*plane).sector;

        S_StartFX(
            (*(*plane).r#type).sfxstop,
            SNCAT_Level,
            &raw mut (*sector).sfx_origin,
            0,
        );

        if (*plane).newspecial != -1 {
            P_SectorChangeSpecial(sector, (*plane).newspecial);
        }

        SECPIC(sector, (*plane).is_ceiling, (*plane).new_image);
    }
}

/// Move a floor to it's destination (up or down).
///
/// RETURNS true if plane_move_t should be removed.
unsafe fn MovePlane(plane: *mut plane_move_t) -> bool {
    // SAFETY: see above
    unsafe {
        let kind = (*plane).r#type;
        let sector = (*plane).sector;
        let is_ceiling = (*plane).is_ceiling;

        match (*plane).direction {
            DIRECTION_STASIS => (*plane).sfxstarted = false,

            DIRECTION_DOWN => {
                let res = AttemptMoveSector(
                    sector,
                    plane,
                    (*plane).startheight.min((*plane).destheight),
                    if is_ceiling { (*plane).crush } else { 0 },
                );

                MakeMovingSound(
                    &raw mut (*plane).sfxstarted,
                    (*kind).sfxdown,
                    &raw mut (*sector).sfx_origin,
                );

                if res == RES_PastDest {
                    plane_arrived(plane);

                    (*plane).speed = (*kind).speed_up;

                    match (*kind).r#type {
                        mov_Plat | mov_Continuous => {
                            (*plane).direction = DIRECTION_WAIT;
                            (*plane).waited = (*kind).wait;
                            (*plane).speed = (*kind).speed_up;
                        }

                        mov_MoveWaitReturn => {
                            if HEIGHT(sector, is_ceiling) == (*plane).startheight {
                                return true; // REMOVE ME
                            }
                            // assume we reached the destination
                            (*plane).direction = DIRECTION_WAIT;
                            (*plane).waited = (*kind).wait;
                            (*plane).speed = (*kind).speed_up;
                        }

                        mov_Toggle => {
                            (*plane).direction = DIRECTION_STASIS;
                            (*plane).olddirection = DIRECTION_UP;
                        }

                        _ => return true, // REMOVE ME
                    }
                } else if res == RES_Crushed || res == RES_Impossible {
                    if (*plane).crush != 0 {
                        (*plane).speed = (*kind).speed_down;

                        if (*plane).speed < 1.5 {
                            (*plane).speed /= 8.0;
                        }
                    } else if (*kind).r#type == mov_MoveWaitReturn {
                        // Go back up
                        (*plane).direction = DIRECTION_UP;
                        (*plane).sfxstarted = false;
                        (*plane).waited = 0;
                        (*plane).speed = (*kind).speed_up;
                    }
                }
            }

            DIRECTION_WAIT => {
                (*plane).waited -= 1;
                if (*plane).waited <= 0 {
                    let dest = if HEIGHT(sector, is_ceiling) == (*plane).destheight {
                        (*plane).startheight
                    } else {
                        (*plane).destheight
                    };

                    let dir = if HEIGHT(sector, is_ceiling) > dest {
                        (*plane).speed = (*kind).speed_down;
                        DIRECTION_DOWN
                    } else {
                        (*plane).speed = (*kind).speed_up;
                        DIRECTION_UP
                    };

                    S_StartFX(
                        (*kind).sfxstart,
                        SNCAT_Level,
                        &raw mut (*sector).sfx_origin,
                        0,
                    );

                    (*plane).direction = dir; // time to go back
                    (*plane).sfxstarted = false;
                }
            }

            DIRECTION_UP => {
                let res = AttemptMoveSector(
                    sector,
                    plane,
                    (*plane).startheight.max((*plane).destheight),
                    if is_ceiling { 0 } else { (*plane).crush },
                );

                MakeMovingSound(
                    &raw mut (*plane).sfxstarted,
                    (*kind).sfxup,
                    &raw mut (*sector).sfx_origin,
                );

                if res == RES_PastDest {
                    plane_arrived(plane);

                    match (*kind).r#type {
                        mov_Plat | mov_Continuous => {
                            (*plane).direction = DIRECTION_WAIT;
                            (*plane).waited = (*kind).wait;
                            (*plane).speed = (*kind).speed_down;
                        }

                        mov_MoveWaitReturn => {
                            if HEIGHT(sector, is_ceiling) == (*plane).startheight {
                                return true; // REMOVE ME
                            }
                            // assume we reached the destination
                            (*plane).direction = DIRECTION_WAIT;
                            (*plane).speed = (*kind).speed_down;
                            (*plane).waited = (*kind).wait;
                        }

                        mov_Toggle => {
                            (*plane).direction = DIRECTION_STASIS;
                            (*plane).olddirection = DIRECTION_DOWN;
                        }

                        _ => return true, // REMOVE ME
                    }
                } else if res == RES_Crushed || res == RES_Impossible {
                    if (*plane).crush != 0 {
                        (*plane).speed = (*kind).speed_up;

                        if (*plane).speed < 1.5 {
                            (*plane).speed /= 8.0;
                        }
                    } else if (*kind).r#type == mov_MoveWaitReturn {
                        // Go back down
                        (*plane).direction = DIRECTION_DOWN;
                        (*plane).sfxstarted = false;
                        (*plane).waited = 0;
                        (*plane).speed = (*kind).speed_down;
                    }
                }
            }

            direction => I_Error(&format!("MovePlane: Unknown direction {direction}")),
        }
    }

    false
}

unsafe fn P_GSS(sec: *mut sector_t, dest: f32, forc: bool) -> *mut sector_t {
    // SAFETY: see above
    unsafe {
        let secnum = sec.offset_from(sectors) as c_int;

        // The sector on the other side of a line.
        let other_side = |i| {
            let is_front = (*P_GetSide(secnum, i, 0)).sector == sec;
            P_GetSector(secnum, i, if is_front { 1 } else { 0 })
        };

        // As in C++, this leaves out line 0.
        let mut i = (*sec).linecount - 1;
        while i != 0 {
            if P_TwoSided(secnum, i) {
                let sector = other_side(i);

                if SECPIC(sector, forc, ptr::null()) != SECPIC(sec, forc, ptr::null())
                    && HEIGHT(sector, forc) == dest
                {
                    return sector;
                }
            }
            i -= 1;
        }

        for i in (0..(*sec).linecount).rev() {
            if P_TwoSided(secnum, i) {
                let sector = other_side(i);
                if (*sector).validcount != validcount {
                    (*sector).validcount = validcount;
                    let sector = P_GSS(sector, dest, forc);
                    if !sector.is_null() {
                        return sector;
                    }
                }
            }
        }
    }

    ptr::null_mut()
}

unsafe fn P_GetSectorSurrounding(sec: *mut sector_t, dest: f32, forc: bool) -> *mut sector_t {
    // SAFETY: see above
    unsafe {
        validcount += 1;
        (*sec).validcount = validcount;
        P_GSS(sec, dest, forc)
    }
}

unsafe fn P_SetupPlaneDirection(
    plane: *mut plane_move_t,
    def: *const movplanedef_c,
    start: f32,
    dest: f32,
) {
    // SAFETY: see above
    unsafe {
        (*plane).startheight = start;
        (*plane).destheight = dest;

        if dest > start {
            (*plane).direction = DIRECTION_UP;

            (*plane).speed = if (*def).speed_up >= 0.0 {
                (*def).speed_up
            } else {
                dest - start
            };
        } else if start > dest {
            (*plane).direction = DIRECTION_DOWN;

            (*plane).speed = if (*def).speed_down >= 0.0 {
                (*def).speed_down
            } else {
                start - dest
            };
        }
    }
}

/// Setup the Floor Action, depending on the linedeftype trigger and the
/// sector info.
unsafe fn P_SetupSectorAction(
    sector: *mut sector_t,
    def: *const movplanedef_c,
    model: *mut sector_t,
) -> *mut plane_move_t {
    let mut model = model;

    // new door thinker
    let plane = new_plane_move();

    // SAFETY: see above
    unsafe {
        let is_ceiling = (*def).is_ceiling;
        let kind = (*def).r#type;

        if is_ceiling {
            (*sector).ceil_move = plane;
        } else {
            (*sector).floor_move = plane;
        }

        (*plane).sector = sector;
        (*plane).crush = (*def).crush_damage;
        (*plane).sfxstarted = false;

        let mut start = HEIGHT(sector, is_ceiling);

        let mut dest = GetSecHeightReference((*def).destref, sector, model);
        dest += (*def).dest;

        if kind == mov_Plat || kind == mov_Continuous || kind == mov_Toggle {
            start = GetSecHeightReference((*def).otherref, sector, model);
            start += (*def).other;
        }

        if (*def).prewait != 0 {
            (*plane).direction = DIRECTION_WAIT;
            (*plane).waited = (*def).prewait;
            (*plane).destheight = dest;
            (*plane).startheight = start;
        } else if kind == mov_Continuous {
            (*plane).direction = if P_Random() & 1 != 0 {
                DIRECTION_UP
            } else {
                DIRECTION_DOWN
            };

            (*plane).speed = if (*plane).direction == DIRECTION_UP {
                (*def).speed_up
            } else {
                (*def).speed_down
            };

            (*plane).destheight = dest;
            (*plane).startheight = start;
        } else if start != dest {
            P_SetupPlaneDirection(plane, def, start, dest);
        } else {
            drop(Box::from_raw(plane));

            if is_ceiling {
                (*sector).ceil_move = ptr::null_mut();
            } else {
                (*sector).floor_move = ptr::null_mut();
            }

            return ptr::null_mut();
        }

        (*plane).tag = (*sector).tag;
        (*plane).r#type = def;
        (*plane).new_image = SECPIC(sector, is_ceiling, ptr::null());
        (*plane).newspecial = -1;
        (*plane).is_ceiling = is_ceiling;
        (*plane).is_elevator = kind == mov_Elevator;
        (*plane).elev_height = (*sector).c_h - (*sector).f_h;

        // -ACB- 10/01/2001 Trigger starting sfx
        // UNNEEDED    sound::StopLoopingFX(&sector->sfx_origin);

        if !(*def).sfxstart.is_null() {
            S_StartFX(
                (*def).sfxstart,
                SNCAT_Level,
                &raw mut (*sector).sfx_origin,
                0,
            );
        }

        let change_first = if is_ceiling {
            DIRECTION_DOWN
        } else {
            DIRECTION_UP
        };
        let number_of = |model: *mut sector_t| {
            let special = (*model).props.special;
            if special.is_null() {
                0
            } else {
                (*special).number
            }
        };

        // change to surrounding
        if (*def).tex[0] == b'-' as c_char {
            model = P_GetSectorSurrounding(sector, (*plane).destheight, is_ceiling);
            if !model.is_null() {
                (*plane).new_image = SECPIC(model, is_ceiling, ptr::null());

                (*plane).newspecial = number_of(model);
            }

            if (*plane).direction == change_first {
                SECPIC(sector, is_ceiling, (*plane).new_image);
                if (*plane).newspecial != -1 {
                    P_SectorChangeSpecial(sector, (*plane).newspecial);
                }
            }
        } else if (*def).tex[0] == b'+' as c_char {
            if !model.is_null()
                && SECPIC(model, is_ceiling, ptr::null()) == SECPIC(sector, is_ceiling, ptr::null())
            {
                model = P_GetSectorSurrounding(model, (*plane).destheight, is_ceiling);
            }

            if !model.is_null() {
                (*plane).new_image = SECPIC(model, is_ceiling, ptr::null());
                (*plane).newspecial = number_of(model);

                if (*plane).direction == change_first {
                    SECPIC(sector, is_ceiling, (*plane).new_image);

                    if (*plane).newspecial != -1 {
                        P_SectorChangeSpecial(sector, (*plane).newspecial);
                    }
                }
            }
        } else if (*def).tex[0] != 0 {
            (*plane).new_image = W_ImageLookup((&raw const (*def).tex).cast(), INS_Flat, 0);
        }
    }

    P_AddActivePlane(plane);

    plane
}

/// BUILD A STAIRCASE!
///
/// -AJA- 1999/07/04: Fixed the problem on MAP20. The next stair's
/// dest height should be relative to the previous stair's dest height
/// (and not just the current height).
///
/// -AJA- 1999/07/29: Split into two functions. The old code could do bad
/// things (e.g. skip a whole staircase) when 2 or more stair sectors
/// were tagged.
unsafe fn EV_BuildOneStair(sec: *mut sector_t, def: *const movplanedef_c) -> bool {
    let mut sec = sec;

    // SAFETY: see above
    unsafe {
        let stairsize = (*def).dest;

        let image = (*sec).floor.image;

        // new floor thinker

        let step = P_SetupSectorAction(sec, def, sec);
        if step.is_null() {
            return false;
        }

        let mut next_height = (*step).destheight + stairsize;

        loop {
            let mut more = false;

            // Find next sector to raise
            //
            // 1. Find 2-sided line with same sector side[0]
            // 2. Other side is the next sector to raise
            //
            for i in 0..(*sec).linecount as usize {
                let line = *(*sec).lines.add(i);

                if (*line).flags & MLF_TwoSided == 0 {
                    continue;
                }

                if sec != (*line).frontsector {
                    continue;
                }

                if sec == (*line).backsector {
                    continue;
                }

                let tsec = (*line).backsector;

                if (*tsec).floor.image != image && !(*def).ignore_texture {
                    continue;
                }

                if (*def).is_ceiling && !(*tsec).ceil_move.is_null() {
                    continue;
                }
                if !(*def).is_ceiling && !(*tsec).floor_move.is_null() {
                    continue;
                }

                let step = P_SetupSectorAction(tsec, def, tsec);
                if !step.is_null() {
                    // Override the destination height
                    P_SetupPlaneDirection(step, def, (*step).startheight, next_height);

                    next_height += stairsize;
                    sec = tsec;
                    more = true;
                }

                break;
            }

            if !more {
                return true;
            }
        }
    }
}

unsafe fn EV_BuildStairs(sec: *mut sector_t, def: *const movplanedef_c) -> bool {
    let mut sec = sec;
    let mut rtn = false;

    // SAFETY: see above
    unsafe {
        while !(*sec).tag_prev.is_null() {
            sec = (*sec).tag_prev;
        }

        while !sec.is_null() {
            // Already moving?  If so, keep going...
            let moving = if (*def).is_ceiling {
                (*sec).ceil_move
            } else {
                (*sec).floor_move
            };

            if moving.is_null() && EV_BuildOneStair(sec, def) {
                rtn = true;
            }
            sec = (*sec).tag_next;
        }
    }

    rtn
}

/// Do Platforms/Floors/Stairs/Ceilings/Doors/Elevators
///
/// # Safety
///
/// The level must be loaded.  `sec` and `def` must be valid, `model` can be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn EV_DoPlane(
    sec: *mut sector_t,
    def: *const movplanedef_c,
    model: *mut sector_t,
) -> bool {
    // SAFETY: see above
    unsafe {
        // Activate all <type> plats that are in_stasis
        match (*def).r#type {
            mov_Plat | mov_Continuous | mov_Toggle => {
                if P_ActivateInStasis((*sec).tag) {
                    return true;
                }
            }

            mov_Stairs => return EV_BuildStairs(sec, def),

            mov_Stop => return P_StasifySector((*sec).tag),

            _ => {}
        }

        if ((*def).is_ceiling || (*def).r#type == mov_Elevator) && !(*sec).ceil_move.is_null() {
            return false;
        }

        if !(*def).is_ceiling && !(*sec).floor_move.is_null() {
            return false;
        }

        // Do Floor action
        !P_SetupSectorAction(sec, def, model).is_null()
    }
}

/// # Safety
///
/// The level must be loaded.  `line` and `def` must be valid, `thing` can be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn EV_ManualPlane(
    line: *mut line_t,
    thing: *mut mobj_t,
    def: *const movplanedef_c,
) -> bool {
    // SAFETY: see above
    unsafe {
        // only front sides can be used

        // if the sector has an active thinker, use it
        let sec = (*line).backsector;
        if sec.is_null() {
            return false;
        }

        let pmov = if (*def).is_ceiling {
            (*sec).ceil_move
        } else {
            (*sec).floor_move
        };

        if !pmov.is_null() && !thing.is_null() {
            if (*def).r#type == mov_MoveWaitReturn {
                let olddir = (*pmov).direction;

                // only players close doors
                let newdir = if olddir != DIRECTION_DOWN && !(*thing).player.is_null() {
                    DIRECTION_DOWN
                } else {
                    DIRECTION_UP
                };
                (*pmov).direction = newdir;

                if newdir != olddir {
                    S_StartFX((*def).sfxstart, SNCAT_Level, &raw mut (*sec).sfx_origin, 0);

                    (*pmov).sfxstarted = (*thing).player.is_null();
                    return true;
                }
            }

            return false;
        }

        EV_DoPlane(sec, def, sec)
    }
}

unsafe fn P_ActivateInStasis(tag: c_int) -> bool {
    let mut result = false;

    active_planes.with_borrow(|planes| {
        for &pmov in planes {
            // SAFETY: the planes in the list exist
            unsafe {
                if (*pmov).direction == DIRECTION_STASIS && (*pmov).tag == tag {
                    (*pmov).direction = (*pmov).olddirection;
                    result = true;
                }
            }
        }
    });

    result
}

unsafe fn P_StasifySector(tag: c_int) -> bool {
    let mut result = false;

    active_planes.with_borrow(|planes| {
        for &pmov in planes {
            // SAFETY: the planes in the list exist
            unsafe {
                if (*pmov).direction != DIRECTION_STASIS && (*pmov).tag == tag {
                    (*pmov).olddirection = (*pmov).direction;
                    (*pmov).direction = DIRECTION_STASIS;

                    result = true;
                }
            }
        }
    });

    result
}

/// # Safety
///
/// The sector must be part of the loaded level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SectorIsLowering(sec: *mut sector_t) -> bool {
    // SAFETY: see above
    unsafe { !(*sec).floor_move.is_null() && (*(*sec).floor_move).direction < 0 }
}

// -AJA- 1999/12/07: cleaned up this donut stuff

/// Special Stuff that can not be categorized
/// Mmmmmmm....  Donuts....
///
/// # Safety
///
/// The level must be loaded.  `s1` must be valid, and have a line with two sides.
/// `sfx` must have four elements.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn EV_DoDonut(s1: *mut sector_t, sfx: *mut *mut sfx_t) -> bool {
    // SAFETY: see above
    unsafe {
        // only the first time
        bridge_setup_donut();

        // ALREADY MOVING?  IF SO, KEEP GOING...
        if !(*s1).floor_move.is_null() {
            return false;
        }

        let s2 = P_GetNextSector(*(*s1).lines, s1, false);

        for i in 0..(*s2).linecount as usize {
            let line = *(*s2).lines.add(i);

            if (*line).flags & MLF_TwoSided == 0 || (*line).backsector == s1 {
                continue;
            }

            let s3 = (*line).backsector;

            // Spawn rising slime
            donut[0].f.sfxup = *sfx;
            donut[0].f.sfxstop = *sfx.add(1);

            let sec = P_SetupSectorAction(s2, &raw const donut[0].f, s3);

            if !sec.is_null() {
                (*sec).destheight = (*s3).f_h;
                (*sec).new_image = (*s3).floor.image;
                (*s2).floor.image = (*sec).new_image;

                // s2->props.special = s3->props.special;
                P_SectorChangeSpecial(s2, (*s3).props.r#type);
            }

            // Spawn lowering donut-hole
            donut[1].f.sfxup = *sfx.add(2);
            donut[1].f.sfxstop = *sfx.add(3);

            let sec = P_SetupSectorAction(s1, &raw const donut[1].f, s1);

            if !sec.is_null() {
                (*sec).destheight = (*s3).f_h;
            }
            return true;
        }
    }

    false
}

unsafe fn SliderCanClose(line: *mut line_t) -> bool {
    // SAFETY: see above
    unsafe { !P_ThingsOnLine(line) }
}

/// RETURNS true if slider_move_t should be removed.
unsafe fn MoveSlider(smov: *mut slider_move_t) -> bool {
    // SAFETY: see above
    unsafe {
        let info = (*smov).info;
        let origin = &raw mut (*(*(*smov).line).frontsector).sfx_origin;

        match (*smov).direction {
            // WAITING
            0 => {
                (*smov).waited -= 1;
                if (*smov).waited <= 0 {
                    if SliderCanClose((*smov).line) {
                        S_StartFX((*info).sfx_start, SNCAT_Level, origin, 0);

                        (*smov).sfxstarted = false;
                        (*smov).direction = DIRECTION_DOWN;
                    } else {
                        // try again soon
                        (*smov).waited = TICRATE / 3;
                    }
                }
            }

            // OPENING
            1 => {
                MakeMovingSound(&raw mut (*smov).sfxstarted, (*info).sfx_open, origin);

                (*smov).opening += (*info).speed;

                // mark line as non-blocking (at some point)
                P_ComputeGaps((*smov).line);

                if (*smov).opening >= (*smov).target {
                    S_StartFX((*info).sfx_stop, SNCAT_Level, origin, 0);

                    (*smov).opening = (*smov).target;
                    (*smov).direction = DIRECTION_WAIT;
                    (*smov).waited = (*info).wait;

                    if (*smov).final_open {
                        let ld = (*smov).line;

                        // clear line special
                        (*ld).slide_door = ptr::null();
                        (*ld).special = ptr::null();

                        // clear the side textures
                        (*(*ld).side[0]).middle.image = ptr::null();
                        (*(*ld).side[1]).middle.image = ptr::null();

                        return true; // REMOVE ME
                    }
                }
            }

            // CLOSING
            -1 => {
                MakeMovingSound(&raw mut (*smov).sfxstarted, (*info).sfx_close, origin);

                (*smov).opening -= (*info).speed;

                // mark line as blocking (at some point)
                P_ComputeGaps((*smov).line);

                if (*smov).opening <= 0.0 {
                    S_StartFX((*info).sfx_stop, SNCAT_Level, origin, 0);

                    return true; // REMOVE ME
                }
            }

            direction => I_Error(&format!("MoveSlider: Unknown direction {direction}")),
        }
    }

    false
}

/// Handle thin horizontal sliding doors.
///
/// # Safety
///
/// The level must be loaded.  `door` and `special` must be valid, `act_line` and
/// `thing` can be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn EV_DoSlider(
    door: *mut line_t,
    act_line: *mut line_t,
    thing: *mut mobj_t,
    special: *const linetype_c,
) -> bool {
    SYS_ASSERT!(!door.is_null());

    // SAFETY: see above
    unsafe {
        let sec = (*door).frontsector;

        if sec.is_null() || (*door).side[0].is_null() || (*door).side[1].is_null() {
            return false;
        }

        let by_player = !thing.is_null() && !(*thing).player.is_null();

        // if the line has an active thinker, use it
        if !(*door).slider_move.is_null() {
            let smov = (*door).slider_move;

            // only players close doors
            if (*smov).direction == DIRECTION_WAIT && by_player {
                (*smov).waited = 0;
                return true;
            }

            return false; // nothing happened
        }

        // new sliding door thinker
        let smov = new_slider_move();

        (*smov).info = &raw const (*special).s;
        (*smov).line = door;
        (*smov).opening = 0.0;
        (*smov).line_len = R_PointToDist(0.0, 0.0, (*door).dx, (*door).dy);
        (*smov).target = (*smov).line_len * (*(*smov).info).distance;

        (*smov).direction = DIRECTION_UP;
        (*smov).sfxstarted = !by_player;
        (*smov).final_open = !act_line.is_null() && (*act_line).count == 1;

        (*door).slide_door = special;
        (*door).slider_move = smov;

        // work-around for RTS-triggered doors, which cannot setup
        // the 'slide_door' field at level load and hence the code
        // which normally blocks the door does not kick in.
        (*door).flags &= !MLF_Blocking;

        P_AddActiveSlider(smov);

        S_StartFX(
            (*special).s.sfx_start,
            SNCAT_Level,
            &raw mut (*sec).sfx_origin,
            0,
        );
    }

    true
}

/// Executes one tic's plane_move_t thinking.
/// Active sectors can destroy themselves, but not each other.
///
/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RunActivePlanes() {
    let mut removed_plane = false;

    // The list can grow while this runs.
    let mut index = 0;
    while let Some(pmov) = active_planes.with_borrow(|planes| planes.get(index).copied()) {
        // SAFETY: see above
        unsafe {
            if MovePlane(pmov) {
                if (*pmov).is_ceiling || (*pmov).is_elevator {
                    (*(*pmov).sector).ceil_move = ptr::null_mut();
                }

                if !(*pmov).is_ceiling {
                    (*(*pmov).sector).floor_move = ptr::null_mut();
                }

                active_planes.with_borrow_mut(|planes| planes[index] = ptr::null_mut());
                drop(Box::from_raw(pmov));

                removed_plane = true;
            }
        }
        index += 1;
    }

    if removed_plane {
        active_planes.with_borrow_mut(|planes| planes.retain(|pmov| !pmov.is_null()));
    }
}

/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RunActiveSliders() {
    let mut removed_slider = false;

    let mut index = 0;
    while let Some(smov) = active_sliders.with_borrow(|sliders| sliders.get(index).copied()) {
        // SAFETY: see above
        unsafe {
            if MoveSlider(smov) {
                (*(*smov).line).slider_move = ptr::null_mut();

                active_sliders.with_borrow_mut(|sliders| sliders[index] = ptr::null_mut());
                drop(Box::from_raw(smov));

                removed_slider = true;
            }
        }
        index += 1;
    }

    if removed_slider {
        active_sliders.with_borrow_mut(|sliders| sliders.retain(|smov| !smov.is_null()));
    }
}
