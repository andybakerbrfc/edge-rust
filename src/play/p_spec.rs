//! EDGE Specials Lines & Floor Code
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_spec.cc`.
//!
//! DESCRIPTION:
//!   -Loads and initializes texture and flat animation sequences.
//!   -Implements utility functions for all alterable sectors.
//!   -Scrolls textures and flats.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::cell::RefCell;
use std::ffi::{CStr, c_int};
use std::ptr;

use log::{debug, warn};

use crate::args::{M_CheckParm, M_GetParm};
use crate::bridge::I_Error;
use crate::c_text::atoi;
use crate::m_math::{M_Angle2Matrix, M_Cos, M_Sin};
use crate::play::SYS_ASSERT;
use crate::play::constants::{
    CF_GODMODE, FLO_UNUSED, MLF_BlockMonsters, MLF_Blocking, MLF_Mirror, MLF_Secret,
    MLF_ShootBlock, MLF_SightBlock, MLF_TwoSided, MSF_Friction, PFL_Bot, SCPT_LEFT, SCPT_RIGHT,
    SNCAT_Level, TICRATE,
};
use crate::play::cpp::{
    CON_PlayerMessageLDF, G_CheckWhenAppear, G_ExitLevel, G_SecretExitLevel,     S_ChangeMusic, S_StartFX, bridge_add_total_secret, bridge_exit_to_hub, bridge_image_height,
    deathmatch,
};
use crate::play::ddf::line::{
    EXFL_BoomTex, EXFL_None, EXFL_SideLower, EXFL_SideUpper, EXFL_Thick, EXIT_Hub, EXIT_None,
    EXIT_Normal, EXIT_Secret, KF_BOOM_SKCK, KF_CARDS, KF_MASK, KF_NONE, KF_SKULLS, KF_STRICTLY_ALL,
    LINEFX_BlockShots, LINEFX_BlockSight, LINEFX_LightWall, LINEFX_OffsetScroll, LINEFX_Scale,
    LINEFX_Skew, LINEFX_Translucency, LINEFX_UnblockThings, LINEFX_VectorScroll, LINSP_BackSector,
    LINSP_MustReach, LITE_None, LITE_Set, PORTFX_Camera, PORTFX_Mirror, PORTFX_None, REF_CEILING,
    REF_HIGHEST, REF_INCLUDE, REF_NEXT, SCPT_LeftLower, SCPT_LeftMiddle, SCPT_LeftRevX,
    SCPT_LeftRevY, SCPT_LeftUpper, SCPT_None, SCPT_RightLower, SCPT_RightMiddle, SCPT_RightUpper,
    SECSP_AirLess, SECSP_Proportional, SECSP_Swimming, SECSP_WholeRegion, SECTFX_AlignCeiling,
    SECTFX_AlignFloor, SECTFX_CurrentForce, SECTFX_LightCeiling, SECTFX_LightFloor,
    SECTFX_PointForce, SECTFX_PushThings, SECTFX_ResetCeiling, SECTFX_ResetFloor,
    SECTFX_ScaleCeiling, SECTFX_ScaleFloor, SECTFX_ScrollCeiling, SECTFX_ScrollFloor,
    SECTFX_SetFriction, SECTFX_WindForce, SLIDE_None, SLP_DetailCeiling, SLP_DetailFloor,
    extrafloordef_c, line_Any, line_manual, line_pushable, line_shootable, line_walkable,
    linetype_c, mov_undefined, sectortype_c, trig_monster, trig_nobot, trig_other, trig_player,
};
use crate::play::ddf::thing::{EF_MONSTER, PW_AcidSuit, PW_Scuba};
use crate::play::e_player::player_t;
use crate::play::p_forces::{P_AddPointForce, P_AddSectorForce};
use crate::play::p_inter::P_DamageMobj;
use crate::play::p_lights::{EV_LightTurnOn, EV_Lights, P_AddAmbientSFX};
use crate::play::p_local::{DAMAGE_COMPUTE, USE_Z_RANGE};
use crate::play::p_maputl::{P_AddExtraFloor, P_FloodExtraFloors, P_RecomputeGapsAroundSector};
use crate::play::p_mobj::{P_MobjGetSfxCategory, mobj_t};
use crate::play::p_plane::{EV_DoDonut, EV_DoPlane, EV_DoSlider, EV_ManualPlane};
use crate::play::p_setup::{
    P_LookupLineType, P_LookupSectorType, lines, numlines, numsectors, sectors,
};
use crate::play::p_switch::{
    P_ButtonIsPressed, P_ChangeSwitchTexture, P_ClearButtons, P_UpdateButtons,
};
use crate::play::p_telept::EV_Teleport;
use crate::play::p_tick::leveltime;
use crate::play::r_defs::{
    line_t, region_properties_t, sector_t, side_t, slope_plane_t, surface_t,
};
use crate::play::r_misc::{R_PointToAngle, R_PointToDist};
use crate::play::rad_trig::RAD_EnableByTag;

/// Level exit timer
static mut levelTimer: bool = false;
static mut levelTimeCount: c_int = 0;

thread_local! {
    //
    // Animating line and sector specials
    //
    static active_line_anims: RefCell<Vec<*mut line_t>> = const { RefCell::new(Vec::new()) };
    static active_sector_anims: RefCell<Vec<*mut sector_t>> = const { RefCell::new(Vec::new()) };
}

/// Empties the list of lines with an animation, for savegames.
#[unsafe(no_mangle)]
pub extern "C" fn P_ClearSpecialLines() {
    active_line_anims.with_borrow_mut(Vec::clear);
}

/// Empties the list of sectors with an animation, for savegames.
#[unsafe(no_mangle)]
pub extern "C" fn P_ClearSpecialSectors() {
    active_sector_anims.with_borrow_mut(Vec::clear);
}

// All unsafe functions below have the same condition, unless they say more.
//
// # Safety
//
// The level must be loaded, and all pointers must be valid.

//
// UTILITIES
//

/// Will return a side_t * given the number of the current sector,
/// the line number, and the side (0/1) that you want.
///
/// # Safety
///
/// The level must be loaded, and have such a sector and line.
pub unsafe fn P_GetSide(currentSector: c_int, line: c_int, side: c_int) -> *mut side_t {
    // SAFETY: see above
    unsafe {
        let linedef = *(*sectors.add(currentSector as usize))
            .lines
            .add(line as usize);

        (*linedef).side[side as usize]
    }
}

/// Will return a sector_t*
///  given the number of the current sector,
///  the line number and the side (0/1) that you want.
///
/// # Safety
///
/// As [`P_GetSide`].
pub unsafe fn P_GetSector(currentSector: c_int, line: c_int, side: c_int) -> *mut sector_t {
    // SAFETY: see above
    unsafe {
        let linedef = *(*sectors.add(currentSector as usize))
            .lines
            .add(line as usize);

        if side != 0 {
            (*linedef).backsector
        } else {
            (*linedef).frontsector
        }
    }
}

/// Given the sector number and the line number, it will tell you whether the
/// line is two-sided or not.
///
/// # Safety
///
/// As [`P_GetSide`].
pub unsafe fn P_TwoSided(sector: c_int, line: c_int) -> bool {
    // SAFETY: see above
    unsafe {
        let linedef = *(*sectors.add(sector as usize)).lines.add(line as usize);

        (*linedef).flags & MLF_TwoSided != 0
    }
}

/// Return sector_t * of sector next to current; NULL if not two-sided line
///
/// # Safety
///
/// The line must be part of the loaded level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_GetNextSector(
    line: *const line_t,
    sec: *const sector_t,
    ignore_selfref: bool,
) -> *mut sector_t {
    // SAFETY: see above
    unsafe {
        if (*line).flags & MLF_TwoSided == 0 {
            return ptr::null_mut();
        }

        // -AJA- 2011/03/31: follow BOOM's logic for self-ref linedefs, which
        //                   fixes the red door of MAP01 of 1024CLAU.wad
        if ignore_selfref && (*line).frontsector == (*line).backsector {
            return ptr::null_mut();
        }

        if ptr::eq((*line).frontsector, sec) {
            return (*line).backsector;
        }

        (*line).frontsector
    }
}

/// -AJA- 2001/05/29: this is an amalgamation of the previous bunch of
///       routines, using the new REF_* flag names.  Now there's just
///       this one big routine -- the compiler's optimiser had better
///       kick in !
///
/// # Safety
///
/// The sector must be part of the loaded level.
pub unsafe fn P_FindSurroundingHeight(r#ref: c_int, sec: *const sector_t) -> f32 {
    // SAFETY: see above
    unsafe {
        let F_C_HEIGHT = |sector: *const sector_t| {
            if r#ref & REF_CEILING != 0 {
                (*sector).c_h
            } else {
                (*sector).f_h
            }
        };

        let mut count = 0;
        let base = F_C_HEIGHT(sec);

        let mut height = if r#ref & REF_INCLUDE != 0 {
            base
        } else if r#ref & REF_HIGHEST != 0 {
            -32000.0 // BOOM compatible value
        } else {
            32000.0
        };

        for i in 0..(*sec).linecount as usize {
            let other = P_GetNextSector(*(*sec).lines.add(i), sec, true);

            if other.is_null() {
                continue;
            }

            let other_h = F_C_HEIGHT(other);

            if r#ref & REF_NEXT != 0 {
                // Note that REF_HIGHEST is used for the NextLowest types, and
                // vice versa, which may seem strange.  It's because the next
                // lowest sector is actually the highest of all adjacent sectors
                // that are lower than the current sector.

                let satisfy = if r#ref & REF_HIGHEST != 0 {
                    other_h < base // next lowest
                } else {
                    other_h > base // next highest
                };

                if !satisfy {
                    continue;
                }
            }

            count += 1;

            if r#ref & REF_HIGHEST != 0 {
                height = height.max(other_h);
            } else {
                height = height.min(other_h);
            }
        }

        if r#ref & REF_NEXT != 0 && count == 0 {
            return base;
        }

        height
    }
}

/// FIND THE SHORTEST BOTTOM TEXTURE SURROUNDING sec
/// AND RETURN IT'S TOP HEIGHT
///
/// -KM- 1998/09/01 Lines.ddf; used to be inlined in p_floors
///
/// # Safety
///
/// The sector must be part of the loaded level.
pub unsafe fn P_FindRaiseToTexture(sec: *mut sector_t) -> f32 {
    // SAFETY: see above
    unsafe {
        let mut minsize = c_int::MAX as f32;
        let secnum = sec.offset_from(sectors) as c_int;

        for i in 0..(*sec).linecount {
            if P_TwoSided(secnum, i) {
                for side in 0..2 {
                    let image = (*P_GetSide(secnum, i, side)).bottom.image;

                    if !image.is_null() {
                        minsize = minsize.min(bridge_image_height(image));
                    }
                }
            }
        }

        (*sec).f_h + minsize
    }
}

/// Returns the FIRST sector that tag refers to.
///
/// -KM- 1998/09/27 Doesn't need a line.
/// -AJA- 1999/09/29: Now returns a sector_t, and has no start.
///
/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_FindSectorFromTag(tag: c_int) -> *mut sector_t {
    // SAFETY: see above
    unsafe {
        for i in 0..numsectors as usize {
            if (*sectors.add(i)).tag == tag {
                return sectors.add(i);
            }
        }
    }

    ptr::null_mut()
}

/// Find minimum light from an adjacent sector
///
/// # Safety
///
/// The sector must be part of the loaded level.
pub unsafe fn P_FindMinSurroundingLight(sector: *mut sector_t, max: c_int) -> c_int {
    let mut min = max;
    // SAFETY: see above
    unsafe {
        for i in 0..(*sector).linecount as usize {
            let line = *(*sector).lines.add(i);
            let check = P_GetNextSector(line, sector, false);

            if check.is_null() {
                continue;
            }

            min = min.min((*check).props.lightlevel);
        }
    }
    min
}

#[unsafe(no_mangle)]
pub extern "C" fn P_AddSpecialLine(ld: *mut line_t) {
    active_line_anims.with_borrow_mut(|anims| {
        // check if already linked
        if !anims.contains(&ld) {
            anims.push(ld);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn P_AddSpecialSector(sec: *mut sector_t) {
    active_sector_anims.with_borrow_mut(|anims| {
        // check if already linked
        if !anims.contains(&sec) {
            anims.push(sec);
        }
    });
}

/// The surfaces of a side which `parts` means: the upper, middle and lower part.
///
/// C++ had these conditions in each of the four functions below.
fn chosen_parts(left: bool, parts: c_int) -> [bool; 3] {
    let flags = if left {
        [SCPT_LeftUpper, SCPT_LeftMiddle, SCPT_LeftLower]
    } else {
        [SCPT_RightUpper, SCPT_RightMiddle, SCPT_RightLower]
    };
    flags.map(|flag| parts & flag != 0)
}

/// Calls `change` for each part of the side which `parts` means.
unsafe fn for_each_part(
    side: *mut side_t,
    left: bool,
    parts: c_int,
    change: impl Fn(*mut surface_t),
) {
    // SAFETY: see above
    let surfaces = unsafe {
        [
            &raw mut (*side).top,
            &raw mut (*side).middle,
            &raw mut (*side).bottom,
        ]
    };

    for (surface, chosen) in surfaces.into_iter().zip(chosen_parts(left, parts)) {
        if chosen {
            change(surface);
        }
    }
}

unsafe fn AdjustScrollParts(
    side: *mut side_t,
    left: bool,
    parts: c_int,
    x_speed: f32,
    y_speed: f32,
) {
    let xmul = if left && parts & SCPT_LeftRevX != 0 {
        -1.0
    } else {
        1.0
    };
    let ymul = if left && parts & SCPT_LeftRevY != 0 {
        -1.0
    } else {
        1.0
    };

    if side.is_null() {
        return;
    }

    // -AJA- this is an inconsistency, needed for compatibility with
    //       original DOOM and Boom.  (Should be SCPT_RIGHT | SCPT_LEFT).
    let parts = if parts == SCPT_None {
        SCPT_RIGHT
    } else {
        parts
    };

    // SAFETY: see above
    unsafe {
        for_each_part(side, left, parts, |surface| {
            (*surface).scroll.x += x_speed * xmul;
            (*surface).scroll.y += y_speed * ymul;
        });
    }
}

unsafe fn AdjustScaleParts(side: *mut side_t, left: bool, parts: c_int, factor: f32) {
    if side.is_null() {
        return;
    }

    let parts = if parts == SCPT_None {
        SCPT_LEFT | SCPT_RIGHT
    } else {
        parts
    };

    // SAFETY: see above
    unsafe {
        for_each_part(side, left, parts, |surface| {
            (*surface).x_mat.x *= factor;
            (*surface).y_mat.y *= factor;
        });
    }
}

unsafe fn AdjustSkewParts(side: *mut side_t, left: bool, parts: c_int, skew: f32) {
    if side.is_null() {
        return;
    }

    let parts = if parts == SCPT_None {
        SCPT_LEFT | SCPT_RIGHT
    } else {
        parts
    };

    // SAFETY: see above
    unsafe {
        for_each_part(side, left, parts, |surface| {
            (*surface).y_mat.x = skew * (*surface).y_mat.y;
        });
    }
}

unsafe fn AdjustLightParts(
    side: *mut side_t,
    left: bool,
    parts: c_int,
    p: *mut region_properties_t,
) {
    if side.is_null() {
        return;
    }

    let parts = if parts == SCPT_None {
        SCPT_LEFT | SCPT_RIGHT
    } else {
        parts
    };

    // SAFETY: see above
    unsafe {
        for_each_part(side, left, parts, |surface| (*surface).override_p = p);
    }
}

unsafe fn P_EFTransferTrans(
    ctrl: *mut sector_t,
    sec: *mut sector_t,
    line: *mut line_t,
    ef: *const extrafloordef_c,
    trans: f32,
) {
    // SAFETY: see above
    unsafe {
        let kind = (*ef).r#type;

        // floor and ceiling

        if (*ctrl).floor.translucency > trans {
            (*ctrl).floor.translucency = trans;
        }

        if (*ctrl).ceil.translucency > trans {
            (*ctrl).ceil.translucency = trans;
        }

        // sides

        if kind & EXFL_Thick == 0 {
            return;
        }

        if kind & (EXFL_SideUpper | EXFL_SideLower) != 0 {
            for i in 0..(*sec).linecount as usize {
                let L = *(*sec).lines.add(i);

                let S = if (*L).frontsector == sec {
                    (*L).side[1]
                } else if (*L).backsector == sec {
                    (*L).side[0]
                } else {
                    ptr::null_mut()
                };

                if S.is_null() {
                    continue;
                }

                if kind & EXFL_SideUpper != 0 {
                    (*S).top.translucency = trans;
                } else {
                    // EXFL_SideLower
                    (*S).bottom.translucency = trans;
                }
            }

            return;
        }

        (*(*line).side[0]).middle.translucency = trans;
    }
}

/// Handles BOOM's line -> tagged line transfers.
unsafe fn P_LineEffect(target: *mut line_t, source: *mut line_t, special: *const linetype_c) {
    // SAFETY: see above
    unsafe {
        let length = R_PointToDist(0.0, 0.0, (*source).dx, (*source).dy);
        let factor = (64.0 / f64::from(length)) as f32;

        let effect = (*special).line_effect;
        let parts = (*special).line_parts;
        let side = (*target).side;

        if effect & LINEFX_Translucency != 0 && (*target).flags & MLF_TwoSided != 0 {
            (*side[0]).middle.translucency = 0.5;
            (*side[1]).middle.translucency = 0.5;
        }

        if effect & LINEFX_VectorScroll != 0 {
            // -AJA- Note: these values are the same as in BOOM, which doesn't
            //       exactly match the description given in boomref.txt, which
            //       suggests that the horizontal speed is proportional to the
            //       tagging line's length.

            let xspeed = (*source).dx / 32.0;
            let yspeed = (*source).dy / 32.0;

            AdjustScrollParts(side[0], false, parts, xspeed, yspeed);

            AdjustScrollParts(side[1], true, parts, xspeed, yspeed);

            P_AddSpecialLine(target);
        }

        if effect & LINEFX_OffsetScroll != 0 && !side[0].is_null() {
            let xspeed = -(*side[0]).middle.offset.x;
            let yspeed = (*side[0]).middle.offset.y;

            AdjustScrollParts(side[0], false, parts, xspeed, yspeed);

            P_AddSpecialLine(target);
        }

        // experimental: unblock line(s)
        if effect & LINEFX_UnblockThings != 0
            && !side[0].is_null()
            && !side[1].is_null()
            && target != source
        {
            (*target).flags &= !(MLF_Blocking | MLF_BlockMonsters);
        }

        // experimental: block bullets/missiles
        if effect & LINEFX_BlockShots != 0 && !side[0].is_null() && !side[1].is_null() {
            (*target).flags |= MLF_ShootBlock;
        }

        // experimental: block monster sight
        if effect & LINEFX_BlockSight != 0 && !side[0].is_null() && !side[1].is_null() {
            (*target).flags |= MLF_SightBlock;
        }

        // experimental: scale wall texture(s) by line length
        if effect & LINEFX_Scale != 0 {
            AdjustScaleParts(side[0], false, parts, factor);
            AdjustScaleParts(side[1], true, parts, factor);
        }

        // experimental: skew wall texture(s) by sidedef Y offset
        if effect & LINEFX_Skew != 0 && !(*source).side[0].is_null() {
            let skew = (*(*source).side[0]).top.offset.x / 128.0;

            AdjustSkewParts(side[0], false, parts, skew);
            AdjustSkewParts(side[1], true, parts, skew);

            if target == source {
                (*(*source).side[0]).middle.offset.x = 0.0;
                (*(*source).side[0]).bottom.offset.x = 0.0;
            }
        }

        // experimental: transfer lighting to wall parts
        if effect & LINEFX_LightWall != 0 {
            let props = &raw mut (*(*source).frontsector).props;
            AdjustLightParts(side[0], false, parts, props);
            AdjustLightParts(side[1], true, parts, props);
        }
    }
}

/// Handles BOOM's line -> tagged sector transfers.
unsafe fn P_SectorEffect(target: *mut sector_t, source: *mut line_t, special: *const linetype_c) {
    if target.is_null() {
        return;
    }

    // SAFETY: see above
    unsafe {
        let length = R_PointToDist(0.0, 0.0, (*source).dx, (*source).dy);
        let angle = R_PointToAngle(0.0, 0.0, -(*source).dx, -(*source).dy);

        let factor = (64.0 / f64::from(length)) as f32;

        let effect = (*special).sector_effect;
        let floor = &raw mut (*target).floor;
        let ceil = &raw mut (*target).ceil;
        let props = &raw mut (*target).props;

        if effect & SECTFX_LightFloor != 0 {
            (*floor).override_p = &raw mut (*(*source).frontsector).props;
        }

        if effect & SECTFX_LightCeiling != 0 {
            (*ceil).override_p = &raw mut (*(*source).frontsector).props;
        }

        if effect & SECTFX_ScrollFloor != 0 {
            (*floor).scroll.x -= (*source).dx / 32.0;
            (*floor).scroll.y -= (*source).dy / 32.0;

            P_AddSpecialSector(target);
        }
        if effect & SECTFX_ScrollCeiling != 0 {
            (*ceil).scroll.x -= (*source).dx / 32.0;
            (*ceil).scroll.y -= (*source).dy / 32.0;

            P_AddSpecialSector(target);
        }

        if effect & SECTFX_PushThings != 0 {
            (*props).push.x += (*source).dx / 320.0;
            (*props).push.y += (*source).dy / 320.0;
        }

        // TODO: this is not 100% correct, because the MSF_Friction flag is
        //       supposed to turn the custom friction on/off, but with this
        //       code, the custom value is either permanent or forgotten.
        if effect & SECTFX_SetFriction != 0 && (*props).r#type & MSF_Friction != 0 {
            if length > 100.0 {
                (*props).friction = (0.8125 + length / 1066.7f32).min(1.0);
            } else {
                (*props).viscosity = (length / 100.0).max(0.2);
            }
        }

        if effect & SECTFX_PointForce != 0 {
            P_AddPointForce(target, length);
        }
        if effect & SECTFX_WindForce != 0 {
            P_AddSectorForce(target, true /* is_wind */, (*source).dx, (*source).dy);
        }
        if effect & SECTFX_CurrentForce != 0 {
            P_AddSectorForce(target, false /* is_wind */, (*source).dx, (*source).dy);
        }

        if effect & SECTFX_ResetFloor != 0 {
            (*floor).override_p = ptr::null_mut();
            (*floor).scroll.x = 0.0;
            (*floor).scroll.y = 0.0;
            (*props).push.x = 0.0;
            (*props).push.y = 0.0;
            (*props).push.z = 0.0;
        }
        if effect & SECTFX_ResetCeiling != 0 {
            (*ceil).override_p = ptr::null_mut();
            (*ceil).scroll.x = 0.0;
            (*ceil).scroll.y = 0.0;
        }

        // set texture alignment
        for (flag, plane) in [(SECTFX_AlignFloor, floor), (SECTFX_AlignCeiling, ceil)] {
            if effect & flag != 0 {
                (*plane).offset.x = -(*(*source).v1).x;
                (*plane).offset.y = -(*(*source).v1).y;

                M_Angle2Matrix(angle, &mut (*plane).x_mat, &mut (*plane).y_mat);
            }
        }

        // set texture scale
        for (flag, plane) in [(SECTFX_ScaleFloor, floor), (SECTFX_ScaleCeiling, ceil)] {
            if effect & flag != 0 {
                (*plane).x_mat.x *= factor;
                (*plane).x_mat.y *= factor;
                (*plane).y_mat.x *= factor;
                (*plane).y_mat.y *= factor;

                (*plane).offset.x *= factor;
                (*plane).offset.y *= factor;
            }
        }
    }
}

unsafe fn P_PortalEffect(ld: *mut line_t) {
    // SAFETY: see above
    unsafe {
        // already linked?
        if !(*ld).portal_pair.is_null() {
            return;
        }

        let number = ld.offset_from(lines);

        if !(*ld).side[1].is_null() {
            warn!("Portal on line #{number} disabled: Not one-sided!");
            return;
        }

        if (*(*ld).special).portal_effect & PORTFX_Mirror != 0 {
            (*ld).flags |= MLF_Mirror;
            return;
        }

        if (*ld).tag <= 0 {
            warn!("Portal on line #{number} disabled: Missing tag.");
            return;
        }

        let is_camera = (*(*ld).special).portal_effect & PORTFX_Camera != 0;

        for i in 0..numlines as usize {
            let other = lines.add(i);

            if other == ld {
                continue;
            }

            if (*other).tag != (*ld).tag {
                continue;
            }

            let h1 = (*(*ld).frontsector).c_h - (*(*ld).frontsector).f_h;
            let h2 = (*(*other).frontsector).c_h - (*(*other).frontsector).f_h;

            if h1 < 1.0 || h2 < 1.0 {
                warn!("Portal on line #{number} disabled: sector is closed.");
                return;
            }

            if is_camera {
                // camera are much less restrictive than pass-able portals
                // (they are also one-way).

                (*ld).portal_pair = other;
                return;
            }

            if !(*other).portal_pair.is_null() {
                warn!("Portal on line #{number} disabled: Partner already a portal.");
                return;
            }

            if !(*other).side[1].is_null() {
                warn!("Portal on line #{number} disabled: Partner not one-sided.");
                return;
            }

            let h_ratio = h1 / h2;

            if !(0.95..=1.05).contains(&h_ratio) {
                warn!("Portal on line #{number} disabled: Partner is different height.");
                return;
            }

            let len_ratio = (*ld).length / (*other).length;

            if !(0.95..=1.05).contains(&len_ratio) {
                warn!("Portal on line #{number} disabled: Partner is different length.");
                return;
            }

            (*ld).portal_pair = other;
            (*other).portal_pair = ld;

            // let renderer (etc) know the portal information
            (*other).special = (*ld).special;

            return; // Success !!
        }

        warn!("Portal on line #{number} disabled: Cannot find partner!");
    }
}

/// As in C++, nothing frees the slope at the end of the level.
unsafe fn DetailSlope_BoundIt(
    ld: *mut line_t,
    sec: *mut sector_t,
    dz1: f32,
    dz2: f32,
) -> *mut slope_plane_t {
    // determine slope's 2D coordinates
    let mut d_close: f32 = 0.0;
    let mut d_far: f32 = 0.0;

    // SAFETY: see above
    unsafe {
        let mut nx = (*ld).dy / (*ld).length;
        let mut ny = -(*ld).dx / (*ld).length;

        if sec == (*ld).backsector {
            nx = -nx;
            ny = -ny;
        }

        let v1 = *(*ld).v1;

        for k in 0..(*sec).linecount as usize {
            let line = *(*sec).lines.add(k);
            for V in [*(*line).v1, *(*line).v2] {
                let dist = nx * (V.x - v1.x) + ny * (V.y - v1.y);

                d_close = d_close.min(dist);
                d_far = d_far.max(dist);
            }
        }

        let number = sec.offset_from(sectors);
        debug!("DETAIL SLOPE in #{number}: dists {d_close:.3} -> {d_far:.3}");

        if d_far - d_close < 0.5 {
            warn!("Detail slope in sector #{number} disabled: no area?!?");
            return ptr::null_mut();
        }

        Box::into_raw(Box::new(slope_plane_t {
            x1: v1.x + nx * d_close,
            y1: v1.y + ny * d_close,
            dz1,
            x2: v1.x + nx * d_far,
            y2: v1.y + ny * d_far,
            dz2,
        }))
    }
}

unsafe fn DetailSlope_Floor(ld: *mut line_t) {
    // SAFETY: see above
    unsafe {
        let number = ld.offset_from(lines);

        if (*ld).side[1].is_null() {
            warn!("Detail slope on line #{number} disabled: Not two-sided!");
            return;
        }

        let mut sec = (*ld).frontsector;

        let mut z1 = (*(*ld).backsector).f_h;
        let mut z2 = (*(*ld).frontsector).f_h;

        if (z1 - z2).abs() < 0.5 {
            warn!("Detail slope on line #{number} disabled: floors are same height");
            return;
        }

        if z1 > z2 {
            sec = (*ld).backsector;

            (z1, z2) = (z2, z1);
        }

        if !(*sec).f_slope.is_null() {
            let number = sec.offset_from(sectors);
            warn!("Detail slope in sector #{number} disabled: floor already sloped!");
            return;
        }

        // limit height difference to no more than player step
        z1 = z1.max(z2 - 24.0);

        (*sec).f_slope = DetailSlope_BoundIt(ld, sec, z1 - (*sec).f_h, z2 - (*sec).f_h);
    }
}

/// C++ also had code to limit the height difference, which was turned off.
unsafe fn DetailSlope_Ceiling(ld: *mut line_t) {
    // SAFETY: see above
    unsafe {
        if (*ld).side[1].is_null() {
            return;
        }

        let mut sec = (*ld).frontsector;

        let mut z1 = (*(*ld).frontsector).c_h;
        let mut z2 = (*(*ld).backsector).c_h;

        if (z1 - z2).abs() < 0.5 {
            let number = ld.offset_from(lines);
            warn!("Detail slope on line #{number} disabled: ceilings are same height");
            return;
        }

        if z1 > z2 {
            sec = (*ld).backsector;

            (z1, z2) = (z2, z1);
        }

        if !(*sec).c_slope.is_null() {
            let number = sec.offset_from(sectors);
            warn!("Detail slope in sector #{number} disabled: ceiling already sloped!");
            return;
        }

        (*sec).c_slope = DetailSlope_BoundIt(ld, sec, z2 - (*sec).c_h, z1 - (*sec).c_h);
    }
}

//
// EVENTS
//
// Events are operations triggered by using, crossing,
// or shooting special lines, or by timed thinkers.
//

/// Called when a special line is activated.
///
/// line is the line to be activated, side is the side activated from,
/// (as lines can only be activated from the right), thing is the thing
/// activating, to check for player/monster only lines trig is how it
/// was activated, ie shot/crossed/pushed.  `line' can be NULL for
/// non-line activations.
///
/// -KM- 1998/09/01 Procedure Written.
///
/// -ACB- 1998/09/11 Return Success or Failure.
///
/// -AJA- 1999/09/29: Updated for new tagged sector links.
///
/// -AJA- 1999/10/21: Allow non-line activation (line == NULL), and
///                   added `typenum' and `tag' parameter.
///
/// -AJA- 2000/01/02: New trigger method `line_Any'.
///
/// -ACB- 2001/01/14: Added Elevator Sector Type
#[allow(clippy::too_many_arguments)]
unsafe fn P_ActivateSpecialLine(
    line: *mut line_t,
    special: *const linetype_c,
    tag: c_int,
    side: c_int,
    thing: *mut mobj_t,
    trig: c_int,
    can_reach: bool,
    no_care_who: bool,
) -> bool {
    let mut texSwitch = false;
    let mut playedSound = false;

    let has_line = !line.is_null();
    let has_thing = !thing.is_null();

    // SAFETY: see above
    unsafe {
        if !G_CheckWhenAppear((*special).appear) {
            if has_line {
                (*line).special = ptr::null();
            }

            return true;
        }

        if trig != line_Any
            && (*special).r#type != trig
            && !((*special).r#type == line_manual && trig == line_pushable)
        {
            return false;
        }

        // Check for use once.
        if has_line && (*line).count == 0 {
            return false;
        }

        // Single sided line
        if trig != line_Any && (*special).singlesided && side == 1 {
            return false;
        }

        let is_player = has_thing && !(*thing).player.is_null();

        // -AJA- 1999/12/07: Height checking.
        if has_line && is_player && (*special).special_flags & LINSP_MustReach != 0 && !can_reach {
            S_StartFX(
                (*(*thing).info).noway_sound,
                P_MobjGetSfxCategory(thing),
                thing.cast(),
                0,
            );

            return false;
        }

        // Check this type of thing can trigger
        if !no_care_who {
            let is_secret = has_line && (*line).flags & MLF_Secret != 0;

            if is_player {
                // Players can only trigger if the trig_player is set
                if (*special).obj & trig_player == 0 {
                    return false;
                }

                // isBot()
                if (*(*thing).player).playerflags & PFL_Bot != 0 && (*special).obj & trig_nobot != 0
                {
                    return false;
                }
            } else if has_thing && (*(*thing).info).extendedflags & EF_MONSTER != 0 {
                // Monsters can only trigger if the trig_monster flag is set
                if (*special).obj & trig_monster == 0 {
                    return false;
                }

                // Monsters don't trigger secrets
                if is_secret {
                    return false;
                }
            } else {
                // Other stuff can only trigger if trig_other is set
                if (*special).obj & trig_other == 0 {
                    return false;
                }

                // Other stuff doesn't trigger secrets
                if is_secret {
                    return false;
                }
            }
        }

        // Check for keys
        // -ACB- 1998/09/11 Key possibilites extended
        if has_thing && !no_care_who && (*special).keys != KF_NONE {
            let req = (*special).keys & KF_MASK;

            // Monsters/Missiles have no keys
            if !is_player {
                return false;
            }

            //
            // New Security Checks, allows for any combination of keys in
            // an AND or OR function. Therefore it extends the possibilities
            // of security above 3 possible combinations..
            //
            // -AJA- Reworked this for the 10 new keys.
            //
            let mut cards = (*(*thing).player).cards;

            if (*special).keys & KF_BOOM_SKCK != 0 {
                // Boom compatibility: treat card and skull types the same
                cards = EXPAND_KEYS(cards);
            }

            let failedsecurity = if (*special).keys & KF_STRICTLY_ALL != 0 {
                (cards & req) != req
            } else {
                (cards & req) == 0
            };

            if failedsecurity {
                let message = (*special).failedmessage.data;
                if !message.is_null() {
                    CON_PlayerMessageLDF((*(*thing).player).pnum, message);
                }

                if !(*special).failed_sfx.is_null() {
                    S_StartFX((*special).failed_sfx, SNCAT_Level, thing.cast(), 0);
                }

                return false;
            }
        }

        // Check if button already pressed
        if has_line && P_ButtonIsPressed(line) {
            return false;
        }

        // Do lights
        // -KM- 1998/09/27 Generalised light types.
        match (*special).l.r#type {
            LITE_Set => {
                EV_LightTurnOn(tag, (*special).l.level);
                texSwitch = true;
            }

            LITE_None => {}

            _ => {
                texSwitch = P_DoSectorsFromTag(tag, |sec| EV_Lights(sec, &raw const (*special).l));
            }
        }

        // -ACB- 1998/09/13 Use teleport define..
        if (*special).t.teleport {
            texSwitch = EV_Teleport(line, tag, thing, &raw const (*special).t);
        }

        if (*special).e_exit == EXIT_Normal {
            G_ExitLevel(5);
            texSwitch = true;
        } else if (*special).e_exit == EXIT_Secret {
            G_SecretExitLevel(5);
            texSwitch = true;
        } else if (*special).e_exit == EXIT_Hub {
            bridge_exit_to_hub(
                (*special).hub_exit,
                if has_line { (*line).tag } else { tag },
            );
            texSwitch = true;
        }

        if (*special).d.dodonut {
            let donut = &(*special).d;
            let mut sfx = [
                donut.d_sfxout,
                donut.d_sfxoutstop,
                donut.d_sfxin,
                donut.d_sfxinstop,
            ];

            texSwitch = P_DoSectorsFromTag(tag, |sec| EV_DoDonut(sec, sfx.as_mut_ptr()));
        }

        //
        // - Plats/Floors -
        //
        // - Doors/Ceilings -
        //
        for plane in [&raw const (*special).f, &raw const (*special).c] {
            if (*plane).r#type != mov_undefined {
                if tag == 0 || (*special).r#type == line_manual {
                    if has_line {
                        texSwitch = EV_ManualPlane(line, thing, plane);
                    }
                } else {
                    let model = if has_line {
                        (*line).frontsector
                    } else {
                        ptr::null_mut()
                    };
                    texSwitch = P_DoSectorsFromTag(tag, |sec| EV_DoPlane(sec, plane, model));
                }
            }
        }

        //
        // - Thin Sliding Doors -
        //
        if (*special).s.r#type != SLIDE_None {
            if has_line && (tag == 0 || (*special).r#type == line_manual) {
                EV_DoSlider(line, line, thing, special);

                // Must handle line count here, since the normal code in p_spec.c
                // will clear the line->special pointer, confusing various bits of
                // code that deal with sliding doors (--> crash).
                if (*line).count > 0 {
                    (*line).count -= 1;
                }

                return true;
            } else if tag != 0 {
                for i in 0..numlines as usize {
                    let other = lines.add(i);

                    if (*other).tag == tag
                        && other != line
                        && EV_DoSlider(other, line, thing, special)
                    {
                        texSwitch = true;
                    }
                }
            }
        }

        if tag > 0 {
            let mut change = |set: &dyn Fn(*mut region_properties_t)| {
                texSwitch |= P_DoSectorsFromTag(tag, |sec| {
                    set(&raw mut (*sec).props);
                    true
                });
            };

            if !(*special).use_colourmap.is_null() {
                change(&|props| (*props).colourmap = (*special).use_colourmap);
            }

            if (*special).gravity != FLO_UNUSED {
                change(&|props| (*props).gravity = (*special).gravity);
            }

            if (*special).friction != FLO_UNUSED {
                change(&|props| (*props).friction = (*special).friction);
            }

            if (*special).viscosity != FLO_UNUSED {
                change(&|props| (*props).viscosity = (*special).viscosity);
            }

            if (*special).drag != FLO_UNUSED {
                change(&|props| (*props).drag = (*special).drag);
            }
        }

        // Tagged line effects
        if has_line && (*special).line_effect != 0 {
            if tag == 0 {
                P_LineEffect(line, line, special);
                texSwitch = true;
            } else {
                for i in 0..numlines as usize {
                    if (*lines.add(i)).tag == tag {
                        P_LineEffect(lines.add(i), line, special);
                        texSwitch = true;
                    }
                }
            }
        }

        // Tagged sector effects
        if has_line && (*special).sector_effect != 0 {
            if tag == 0 {
                if (*special).special_flags & LINSP_BackSector != 0 {
                    P_SectorEffect((*line).backsector, line, special);
                } else {
                    P_SectorEffect((*line).frontsector, line, special);
                }

                texSwitch = true;
            } else {
                texSwitch |= P_DoSectorsFromTag(tag, |sec| {
                    P_SectorEffect(sec, line, special);
                    true
                });
            }
        }

        if (*special).trigger_effect != 0 && tag > 0 {
            RAD_EnableByTag(thing, tag, (*special).trigger_effect < 0);
            texSwitch = true;
        }

        if !(*special).ambient_sfx.is_null() && tag > 0 {
            texSwitch |= P_DoSectorsFromTag(tag, |sec| {
                P_AddAmbientSFX(sec, (*special).ambient_sfx);
                true
            });
        }

        if (*special).music != 0 {
            S_ChangeMusic((*special).music, true);
            texSwitch = true;
        }

        if !(*special).activate_sfx.is_null() {
            if has_line {
                let origin = &raw mut (*(*line).frontsector).sfx_origin;
                S_StartFX((*special).activate_sfx, SNCAT_Level, origin, 0);
            } else if has_thing {
                S_StartFX(
                    (*special).activate_sfx,
                    P_MobjGetSfxCategory(thing),
                    thing.cast(),
                    0,
                );
            }

            playedSound = true;
        }

        // reduce count & clear special if necessary
        if has_line && texSwitch {
            if (*line).count != -1 {
                (*line).count -= 1;

                if (*line).count == 0 {
                    (*line).special = ptr::null();
                }
            }
            // -KM- 1998/09/27 Reversable linedefs.
            if !(*line).special.is_null() && (*special).newtrignum != 0 {
                (*line).special = if (*special).newtrignum <= 0 {
                    ptr::null()
                } else {
                    P_LookupLineType((*special).newtrignum)
                };
            }

            P_ChangeSwitchTexture(
                line,
                !(*line).special.is_null() && (*special).newtrignum == 0,
                (*special).special_flags,
                playedSound,
            );
        }
    }

    true
}

/// A macro in `cpp/ddf/line.h`.
fn EXPAND_KEYS(set: c_int) -> c_int {
    set | ((set & KF_CARDS) << 4) | ((set & KF_SKULLS) >> 4)
}

/// Called every time a thing origin is about
/// to cross a line with a non-zero special.
///
/// -KM- 1998/09/01 Now much simpler
/// -ACB- 1998/09/12 Return success/failure
///
/// # Safety
///
/// The line must be part of the loaded level and have a special.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_CrossSpecialLine(
    ld: *mut line_t,
    side: c_int,
    thing: *mut mobj_t,
) -> bool {
    // SAFETY: see above
    unsafe {
        P_ActivateSpecialLine(
            ld,
            (*ld).special,
            (*ld).tag,
            side,
            thing,
            line_walkable,
            true,
            false,
        )
    }
}

/// Called when a thing shoots a special line.
///
/// # Safety
///
/// As [`P_CrossSpecialLine`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ShootSpecialLine(ld: *mut line_t, side: c_int, thing: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        P_ActivateSpecialLine(
            ld,
            (*ld).special,
            (*ld).tag,
            side,
            thing,
            line_shootable,
            true,
            false,
        );
    }
}

/// Called when a thing uses a special line.
/// Only the front sides of lines are usable.
///
/// -KM- 1998/09/01 Uses new lines.ddf code in p_spec.c
///
/// -ACB- 1998/09/07 Uses the return value to discern if a move if possible.
///
/// -AJA- 1999/12/07: New parameters `open_bottom' and `open_top',
///       which give a vertical range through which the linedef is
///       accessible.  Could be used for smarter switches, like one on
///       a lower wall-part which is out of reach (e.g. MAP02).
///
/// # Safety
///
/// As [`P_CrossSpecialLine`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_UseSpecialLine(
    thing: *mut mobj_t,
    line: *mut line_t,
    side: c_int,
    open_bottom: f32,
    open_top: f32,
) -> bool {
    // SAFETY: see above
    unsafe {
        let can_reach =
            (*thing).z < open_top && (*thing).z + (*thing).height + USE_Z_RANGE >= open_bottom;

        P_ActivateSpecialLine(
            line,
            (*line).special,
            (*line).tag,
            side,
            thing,
            line_pushable,
            can_reach,
            false,
        )
    }
}

/// Called by the RTS `ACTIVATE_LINETYPE' primitive, and also the code
/// pointer in things.ddf of the same name.  Thing can be NULL.
///
/// -AJA- 1999/10/21: written.
///
/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RemoteActivation(
    thing: *mut mobj_t,
    typenum: c_int,
    tag: c_int,
    side: c_int,
    method: c_int,
) {
    // SAFETY: see above
    unsafe {
        let spec = P_LookupLineType(typenum);

        P_ActivateSpecialLine(
            ptr::null_mut(),
            spec,
            tag,
            side,
            thing,
            method,
            true,
            thing.is_null(),
        );
    }
}

/// `swim_special` is the special of the water in which the player swims.
unsafe fn PlayerInProperties(
    player: *mut player_t,
    bz: f32,
    tz: f32,
    f_h: f32,
    c_h: f32,
    props: *mut region_properties_t,
    swim_special: &mut *const sectortype_c,
) {
    // SAFETY: see above
    unsafe {
        let special = (*props).special;

        if special.is_null() || c_h < f_h {
            return;
        }

        if !G_CheckWhenAppear((*special).appear) {
            return;
        }

        let mo = (*player).mo;
        let flags = (*special).special_flags;

        // breathing support
        // (Mouth is where the eye is !)
        //
        let mouth_z = (*mo).z + (*player).viewz;

        if flags & SECSP_AirLess != 0
            && mouth_z >= f_h
            && mouth_z <= c_h
            && (*player).powers[PW_Scuba as usize] <= 0.0
        {
            (*player).air_in_lungs -= 1;
            (*player).underwater = true;

            let choke_damage = &raw const (*(*mo).info).choke_damage;

            if (*player).air_in_lungs <= 0 && (leveltime % (1 + (*choke_damage).delay)) == 0 {
                let damage = DAMAGE_COMPUTE(choke_damage);

                if damage != 0.0 {
                    P_DamageMobj(
                        mo,
                        ptr::null_mut(),
                        ptr::null_mut(),
                        damage,
                        choke_damage,
                        false,
                    );
                }
            }
        }

        if flags & SECSP_Swimming != 0 && mouth_z >= f_h && mouth_z <= c_h {
            (*player).swimming = true;
            *swim_special = special;
        }

        if flags & SECSP_Swimming != 0 && (*mo).z >= f_h && (*mo).z <= c_h {
            (*player).wet_feet = true;
        }

        let mut factor = 1.0f32;

        if flags & SECSP_WholeRegion != 0 {
            if flags & SECSP_Proportional != 0 {
                // only partially in region -- mitigate damage

                if tz > c_h {
                    factor -= factor * (tz - c_h) / (tz - bz);
                }

                if bz < f_h {
                    factor -= factor * (f_h - bz) / (tz - bz);
                }
            } else if bz > c_h || tz < f_h {
                factor = 0.0;
            }
        } else {
            // Not touching the floor ?
            if (*mo).z > f_h + 2.0 {
                return;
            }
        }

        if (*player).powers[PW_AcidSuit as usize] != 0.0 {
            factor = 0.0;
        }

        let special_damage = &raw const (*special).damage;

        if factor > 0.0 && (leveltime % (1 + (*special_damage).delay)) == 0 {
            let damage = DAMAGE_COMPUTE(special_damage);

            if damage != 0.0 {
                P_DamageMobj(
                    mo,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    damage * factor,
                    special_damage,
                    false,
                );
            }
        }

        if (*special).secret {
            (*player).secretcount += 1;

            (*props).r#type = 0;
            (*props).special = ptr::null();
        }

        if (*special).e_exit != EXIT_None {
            (*player).cheats &= !CF_GODMODE;

            if (*player).health <= (*special_damage).nominal {
                S_StartFX(
                    (*(*mo).info).deathsound,
                    P_MobjGetSfxCategory(mo),
                    mo.cast(),
                    0,
                );

                // -KM- 1998/12/16 We don't want to alter the special type,
                //   modify the sector's attributes instead.
                (*props).special = ptr::null();

                if (*special).e_exit == EXIT_Secret {
                    G_SecretExitLevel(1);
                } else {
                    G_ExitLevel(1);
                }
            }
        }
    }
}

/// Called every tic frame that the player origin is in a special sector
///
/// -KM- 1998/09/27 Generalised for sectors.ddf
/// -AJA- 1999/10/09: Updated for new sector handling.
///
/// # Safety
///
/// The level must be loaded, and the player must have an object.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_PlayerInSpecialSector(player: *mut player_t, sec: *mut sector_t) {
    // SAFETY: see above
    unsafe {
        let mo = (*player).mo;

        let bz = (*mo).z;
        let tz = (*mo).z + (*mo).height;

        let was_underwater = (*player).underwater;
        let was_swimming = (*player).swimming;

        let mut swim_special = ptr::null();

        (*player).swimming = false;
        (*player).underwater = false;
        (*player).wet_feet = false;

        // traverse extrafloor list
        let mut floor_h = (*sec).f_h;

        let mut S = (*sec).bottom_ef;
        let mut L = (*sec).bottom_liq;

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
            if (*C).bottom_h < floor_h || (*C).bottom_h > (*sec).c_h {
                continue;
            }

            PlayerInProperties(
                player,
                bz,
                tz,
                floor_h,
                (*C).top_h,
                (*C).p,
                &mut swim_special,
            );

            floor_h = (*C).top_h;
        }

        PlayerInProperties(
            player,
            bz,
            tz,
            floor_h,
            (*sec).c_h,
            (*sec).p,
            &mut swim_special,
        );

        let info = (*mo).info;

        // breathing support: handle gasping when leaving the water
        if was_underwater && !(*player).underwater {
            if (*player).air_in_lungs <= (*info).lung_capacity - (*info).gasp_start
                && !(*info).gasp_sound.is_null()
            {
                S_StartFX((*info).gasp_sound, P_MobjGetSfxCategory(mo), mo.cast(), 0);
            }

            (*player).air_in_lungs = (*info).lung_capacity;
        }

        // -AJA- 2008/01/20: water splash sounds for players
        if !was_swimming && (*player).swimming {
            SYS_ASSERT!(!swim_special.is_null());

            if (*player).splashwait == 0 && !(*swim_special).splash_sfx.is_null() {
                S_StartFX((*swim_special).splash_sfx, SNCAT_Level, mo.cast(), 0);
            }
        } else if was_swimming && !(*player).swimming {
            (*player).splashwait = TICRATE;
        }
    }
}

unsafe fn ApplyScroll(surface: *mut surface_t) {
    // prevent loss of precision (eventually stops the scrolling)

    // SAFETY: see above
    unsafe {
        (*surface).offset.x = ((*surface).offset.x + (*surface).scroll.x) % 4096.0;
        (*surface).offset.y = ((*surface).offset.y + (*surface).scroll.y) % 4096.0;
    }
}

/// Animate planes, scroll walls, etc.
///
/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_UpdateSpecials() {
    // SAFETY: see above.  The lines and sectors in the lists are part of the level
    unsafe {
        // LEVEL TIMER
        if levelTimer {
            levelTimeCount -= 1;

            if levelTimeCount == 0 {
                G_ExitLevel(1);
            }
        }

        // ANIMATE LINE SPECIALS
        // -KM- 1998/09/01 Lines.ddf
        active_line_anims.with_borrow(|anims| {
            for &ld in anims {
                // -KM- 1999/01/31 Use new method.
                // -AJA- 1999/07/01: Handle both sidedefs.
                for side in (*ld).side {
                    if !side.is_null() {
                        ApplyScroll(&raw mut (*side).top);
                        ApplyScroll(&raw mut (*side).middle);
                        ApplyScroll(&raw mut (*side).bottom);
                    }
                }
            }
        });

        // ANIMATE SECTOR SPECIALS
        active_sector_anims.with_borrow(|anims| {
            for &sec in anims {
                ApplyScroll(&raw mut (*sec).floor);
                ApplyScroll(&raw mut (*sec).ceil);
            }
        });

        // DO BUTTONS
        P_UpdateButtons();
    }
}

//
//  SPECIAL SPAWNING
//

/// This function is called at the start of every level.  It parses command line
/// parameters for level timer, spawns passive special sectors, (ie sectors that
/// act even when a player is not in them, and counts total secrets) spawns
/// passive lines, (ie scrollers) and resets floor/ceiling movement.
///
/// -KM- 1998/09/27 Generalised for sectors.ddf
/// -KM- 1998/11/25 Lines with auto tag are automatically triggered.
///
/// -AJA- split into two, the first is called _before_ things are
///       loaded, and the second one _afterwards_.
///
/// # Safety
///
/// The lines and sectors of the level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SpawnSpecials1() {
    P_ClearSpecialSectors();
    P_ClearSpecialLines();

    P_ClearButtons();

    // SAFETY: see above
    unsafe {
        // See if -TIMER needs to be used.
        levelTimer = false;

        let is_deathmatch = deathmatch > 0;

        if M_CheckParm(c"-avg".as_ptr()) != 0 && is_deathmatch {
            levelTimer = true;
            levelTimeCount = 20 * 60 * TICRATE;
        }

        let s = M_GetParm(c"-timer".as_ptr());
        if !s.is_null() && is_deathmatch {
            let time = atoi(CStr::from_ptr(s).to_bytes()).wrapping_mul(60 * TICRATE);
            levelTimer = true;
            levelTimeCount = time;
        }

        for i in 0..numlines as usize {
            let ld = lines.add(i);
            let special = (*ld).special;

            if special.is_null() {
                (*ld).count = 0;
                continue;
            }

            // -AJA- 1999/10/23: weed out non-appearing lines.
            if !G_CheckWhenAppear((*special).appear) {
                (*ld).special = ptr::null();
                continue;
            }

            (*ld).count = (*special).count;

            // -AJA- 2007/12/29: Portal effects
            if (*special).portal_effect != PORTFX_None {
                P_PortalEffect(ld);
            }

            // Extrafloor creation
            if (*special).ef.r#type != EXFL_None && (*ld).tag > 0 {
                let ctrl = (*ld).frontsector;

                let mut tsec = P_FindSectorFromTag((*ld).tag);
                while !tsec.is_null() {
                    spawn_extrafloor(tsec, ctrl, ld, special);
                    tsec = (*tsec).tag_next;
                }
            }

            // Detail slopes
            if (*special).slope_type & SLP_DetailFloor != 0 {
                DetailSlope_Floor(ld);
            }
            if (*special).slope_type & SLP_DetailCeiling != 0 {
                DetailSlope_Ceiling(ld);
            }
        }
    }
}

/// Part of `P_SpawnSpecials1`.
unsafe fn spawn_extrafloor(
    tsec: *mut sector_t,
    ctrl: *mut sector_t,
    ld: *mut line_t,
    special: *const linetype_c,
) {
    // SAFETY: see above
    unsafe {
        if (*special).ef.r#type & EXFL_BoomTex != 0 && (*ctrl).f_h <= (*tsec).f_h {
            (*tsec).props.colourmap = (*ctrl).props.colourmap;

            // FIXME: BOOM's invisible floor feature
            return;
        }

        P_AddExtraFloor(tsec, ld);

        // transfer any translucency
        if (*special).translucency <= 0.99 {
            P_EFTransferTrans(
                ctrl,
                tsec,
                ld,
                &raw const (*special).ef,
                (*special).translucency,
            );
        }

        // update the line gaps & things:
        P_RecomputeGapsAroundSector(tsec);

        P_FloodExtraFloors(tsec);
    }
}

/// # Safety
///
/// The whole level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SpawnSpecials2(autotag: c_int) {
    // SAFETY: see above
    unsafe {
        //
        // Init special SECTORs.
        //

        for i in 0..numsectors as usize {
            let sector = sectors.add(i);

            if !(*sector).props.special.is_null() {
                spawn_special_sector(sector);
            }
        }

        //
        // Init special LINEs.
        //
        // -ACB- & -JC- 1998/06/10 Implemented additional scroll effects
        //
        // -ACB- Added the code
        // -JC-  Designed and contributed code
        // -KM-  Removed Limit
        // -KM- 1998/09/01 Added lines.ddf support
        //
        for i in 0..numlines as usize {
            let ld = lines.add(i);
            let special = (*ld).special;

            if special.is_null() {
                continue;
            }

            let (xspeed, yspeed) = ((*special).s_xspeed, (*special).s_yspeed);

            if xspeed != 0.0 || yspeed != 0.0 {
                AdjustScrollParts(
                    (*ld).side[0],
                    false,
                    (*special).scroll_parts,
                    xspeed,
                    yspeed,
                );

                AdjustScrollParts((*ld).side[1], true, (*special).scroll_parts, xspeed, yspeed);

                P_AddSpecialLine(ld);
            }

            // -AJA- 1999/06/30: Translucency effect.
            if (*special).translucency <= 0.99 {
                for side in (*ld).side {
                    if !side.is_null() {
                        (*side).middle.translucency = (*special).translucency;
                    }
                }
            }

            if (*special).autoline {
                P_ActivateSpecialLine(
                    ld,
                    (*ld).special,
                    (*ld).tag,
                    0,
                    ptr::null_mut(),
                    line_Any,
                    true,
                    true,
                );
            }

            // -KM- 1998/11/25 This line should be pushed automatically
            if autotag != 0 && !(*ld).special.is_null() && (*ld).tag == autotag {
                P_ActivateSpecialLine(
                    ld,
                    (*ld).special,
                    (*ld).tag,
                    0,
                    ptr::null_mut(),
                    line_pushable,
                    true,
                    true,
                );
            }
        }
    }
}

/// Part of `P_SpawnSpecials2`.
unsafe fn spawn_special_sector(sector: *mut sector_t) {
    // SAFETY: see above
    unsafe {
        let secSpecial = (*sector).props.special;
        let props = &raw mut (*sector).props;

        if !G_CheckWhenAppear((*secSpecial).appear) {
            P_SectorChangeSpecial(sector, 0);
            return;
        }

        if (*secSpecial).l.r#type != LITE_None {
            EV_Lights(sector, &raw const (*secSpecial).l);
        }

        if (*secSpecial).secret {
            bridge_add_total_secret();
        }

        if !(*secSpecial).use_colourmap.is_null() {
            (*props).colourmap = (*secSpecial).use_colourmap;
        }

        if !(*secSpecial).ambient_sfx.is_null() {
            P_AddAmbientSFX(sector, (*secSpecial).ambient_sfx);
        }

        // - Plats/Floors -
        if (*secSpecial).f.r#type != mov_undefined {
            EV_DoPlane(sector, &raw const (*secSpecial).f, sector);
        }

        // - Doors/Ceilings -
        if (*secSpecial).c.r#type != mov_undefined {
            EV_DoPlane(sector, &raw const (*secSpecial).c, sector);
        }

        (*props).gravity = (*secSpecial).gravity;
        (*props).friction = (*secSpecial).friction;
        (*props).viscosity = (*secSpecial).viscosity;
        (*props).drag = (*secSpecial).drag;

        // compute pushing force
        if (*secSpecial).push_speed > 0.0 || (*secSpecial).push_zspeed > 0.0 {
            let mul = (*secSpecial).push_speed / 100.0;

            (*props).push.x += M_Cos((*secSpecial).push_angle) * mul;
            (*props).push.y += M_Sin((*secSpecial).push_angle) * mul;
            (*props).push.z += (*secSpecial).push_zspeed / 100.0;
        }

        // Scrollers
        let planes = [
            (&raw const (*secSpecial).f, &raw mut (*sector).floor),
            (&raw const (*secSpecial).c, &raw mut (*sector).ceil),
        ];
        for (def, surface) in planes {
            if (*def).scroll_speed > 0.0 {
                let dx = M_Cos((*def).scroll_angle);
                let dy = M_Sin((*def).scroll_angle);

                (*surface).scroll.x -= dx * (*def).scroll_speed / 32.0;
                (*surface).scroll.y -= dy * (*def).scroll_speed / 32.0;

                P_AddSpecialSector(sector);
            }
        }
    }
}

/// -KM- 1998/09/27 This helper function is used to do stuff to all the
///                 sectors with the specified line's tag.
///
/// -AJA- 1999/09/29: Updated for new tagged sector links.
unsafe fn P_DoSectorsFromTag(tag: c_int, mut func: impl FnMut(*mut sector_t) -> bool) -> bool {
    let mut rtn = false;

    // SAFETY: see above
    unsafe {
        let mut tsec = P_FindSectorFromTag(tag);
        while !tsec.is_null() {
            if func(tsec) {
                rtn = true;
            }
            tsec = (*tsec).tag_next;
        }
    }

    rtn
}

/// # Safety
///
/// The sector must be part of the loaded level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SectorChangeSpecial(sec: *mut sector_t, new_type: c_int) {
    // SAFETY: see above
    unsafe {
        (*sec).props.r#type = new_type.max(0);

        (*sec).props.special = P_LookupSectorType((*sec).props.r#type);
    }
}
