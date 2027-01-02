//! EDGE Teleport Code
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_telept.cc`.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::ffi::c_int;
use std::ptr;

use crate::m_math::{M_Cos, M_Sin, angle_t};
use crate::play::constants::ANG90;
use crate::play::cpp::{R_StartFading, displayplayer, players, telept_effect, telept_flash};
use crate::play::ddf::line::{
    TELSP_Flipped, TELSP_Line, TELSP_Relative, TELSP_Rotate, TELSP_SameAbsDir, TELSP_SameHeight,
    TELSP_SameOffset, TELSP_SameSpeed, TELSP_Silent, teleportdef_c,
};
use crate::play::ddf::thing::{EF_NEVERTARGET, MF_MISSILE, mobjtype_c};
use crate::play::p_map::P_TeleportMove;
use crate::play::p_mobj::{P_MobjCreateObject, P_SetMobjStateDeferred, mobj_t};
use crate::play::p_setup::{lines, numlines, numsectors, sectors};
use crate::play::r_defs::line_t;
use crate::play::r_misc::R_PointToAngle;

const TELE_FUDGE: f32 = 0.1;

const ANG180: angle_t = 0x8000_0000;

/// From cpp/src/dm_defs.h.
const INVISIBLE: f32 = 0.0;

// `teleportspecial_e` in cpp/ddf/line.h

// The C++ side checks the same numbers, in cpp/src/rust_layout.cc.

/// # Safety
///
/// The level must be loaded.
unsafe fn FindTeleportMan(tag: c_int, info: *const mobjtype_c) -> *mut mobj_t {
    // SAFETY: the sectors and everything in their lists exist
    unsafe {
        for i in 0..numsectors as usize {
            let sector = sectors.add(i);
            if (*sector).tag != tag {
                continue;
            }

            let mut sub = (*sector).subsectors;
            while !sub.is_null() {
                let mut mo = (*sub).thinglist;
                while !mo.is_null() {
                    if (*mo).info == info && (*mo).extendedflags & EF_NEVERTARGET == 0 {
                        return mo;
                    }
                    mo = (*mo).snext;
                }
                sub = (*sub).sec_next;
            }
        }
    }

    ptr::null_mut() // not found
}

/// # Safety
///
/// The level must be loaded.
unsafe fn FindTeleportLine(tag: c_int, original: *mut line_t) -> *mut line_t {
    // SAFETY: the lines exist
    unsafe {
        for i in 0..numlines as usize {
            let line = lines.add(i);
            if (*line).tag != tag {
                continue;
            }

            if line == original {
                continue;
            }

            return line;
        }
    }

    ptr::null_mut() // not found
}

/// Teleportation is an effect which is simulated by searching for the first
/// special[MOBJ_TELEPOS] in a sector with the same tag as the activation line,
/// moving an object from one sector to another upon the MOBJ_TELEPOS found, and
/// possibly spawning an effect object (i.e teleport flash) at either the entry &
/// exit points or both.
///
/// -KM- 1998/09/01 Added stuff for lines.ddf (mostly sounds)
///
/// -ACB- 1998/09/11 Reformatted and cleaned up.
///
/// -ACB- 1998/09/12 Teleport delay setting from linedef.
///
/// -ACB- 1998/09/13 used effect objects: the objects themselves make any sound and
///                  the in effect object can be different to the out object.
///
/// -ACB- 1998/09/13 Removed the missile checks: no need since this would have been
///                  Checked at the linedef stage.
///
/// -KM- 1998/11/25 Changed Erik's code a bit, Teleport flash still appears.
/// if def faded_teleportation == 1, doesn't if faded_teleportation == 2
///
/// -ES- 1998/11/28 Changed Kester's code a bit :-) Teleport method can now be
/// toggled in the menu. (That is the way it should be. -KM)
///
/// -KM- 1999/01/31 Search only the target sector, not the entire map.
///
/// -AJA- 1999/07/12: Support for TELEPORT_SPECIAL in lines.ddf.
/// -AJA- 1999/07/30: Updated for extra floor support.
/// -AJA- 1999/10/21: Allow line to be NULL, and added `tag' param.
/// -AJA- 2004/10/08: Reworked for Silent and Line-to-Line teleporters
///                   (based on the logic in prBoom's p_telept.c code).
///
/// # Safety
///
/// The level must be loaded.  The line and the thing can be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn EV_Teleport(
    line: *mut line_t,
    tag: c_int,
    thing: *mut mobj_t,
    def: *const teleportdef_c,
) -> bool {
    if thing.is_null() {
        return false;
    }

    // SAFETY: the definition and the thing exist, and so does everything in the
    // level
    unsafe {
        let special = (*def).special;

        let oldx = (*thing).x;
        let oldy = (*thing).y;
        let oldz = (*thing).z;

        let mut new_x;
        let mut new_y;
        let mut new_z;

        let mut dest_ang;
        let line_ang = if line.is_null() {
            0
        } else {
            R_PointToAngle(0.0, 0.0, (*line).dx, (*line).dy)
        };
        let source_ang = ANG90.wrapping_add(line_ang);

        let mut currmobj = ptr::null_mut();
        let mut currline = ptr::null_mut();

        let mut flipped = special & TELSP_Flipped != 0;

        let mut player = (*thing).player;
        // exclude voodoo dolls
        if !player.is_null() && (*player).mo != thing {
            player = ptr::null_mut();
        }

        if special & TELSP_Line != 0 {
            if line.is_null() || tag <= 0 {
                return false;
            }

            currline = FindTeleportLine(tag, line);

            if currline.is_null() {
                return false;
            }

            new_x = (*(*currline).v1).x + (*currline).dx / 2.0;
            new_y = (*(*currline).v1).y + (*currline).dy / 2.0;

            let front = (*currline).frontsector;
            new_z = if front.is_null() {
                -32000.0
            } else {
                (*front).f_h
            };

            let back = (*currline).backsector;
            if !back.is_null() {
                new_z = if new_z > (*back).f_h {
                    new_z
                } else {
                    (*back).f_h
                };
            }

            dest_ang = R_PointToAngle(0.0, 0.0, (*currline).dx, (*currline).dy).wrapping_add(ANG90);

            flipped = !flipped; // match Boom's logic
        } else {
            /* thing-based teleport */
            if (*def).outspawnobj.is_null() {
                return false;
            }

            currmobj = FindTeleportMan(tag, (*def).outspawnobj);

            if currmobj.is_null() {
                return false;
            }

            new_x = (*currmobj).x;
            new_y = (*currmobj).y;
            new_z = (*currmobj).z;

            dest_ang = (*currmobj).angle;
        }

        /* --- Angle handling --- */

        if flipped {
            dest_ang = dest_ang.wrapping_add(ANG180);
        }

        let new_ang = if special & TELSP_Relative != 0 {
            (*thing)
                .angle
                .wrapping_add(dest_ang.wrapping_sub(source_ang))
        } else if special & TELSP_SameAbsDir != 0 {
            (*thing).angle
        } else if special & TELSP_Rotate != 0 {
            (*thing).angle.wrapping_add(dest_ang)
        } else {
            dest_ang
        };

        /* --- Offset handling --- */

        if !line.is_null() && special & TELSP_SameOffset != 0 {
            let pos = if (*line).dx.abs() > (*line).dy.abs() {
                (oldx - (*(*line).v1).x) / (*line).dx
            } else {
                (oldy - (*(*line).v1).y) / (*line).dy
            };

            if !currline.is_null() {
                let mut dx = (*currline).dx * (pos - 0.5);
                let mut dy = (*currline).dy * (pos - 0.5);

                if flipped {
                    dx = -dx;
                    dy = -dy;
                }

                new_x += dx;
                new_y += dy;

                // move a little distance away from the line, in case that line
                // is special (e.g. another teleporter), in order to prevent it
                // from being triggered.

                new_x += TELE_FUDGE * M_Cos(dest_ang);
                new_y += TELE_FUDGE * M_Sin(dest_ang);
            } else if !currmobj.is_null() {
                let dx = (*line).dx * (pos - 0.5);
                let dy = (*line).dy * (pos - 0.5);

                // we need to rotate the offset vector
                let offset_ang = dest_ang.wrapping_sub(source_ang);

                let s = M_Sin(offset_ang);
                let c = M_Cos(offset_ang);

                new_x += dx * c - dy * s;
                new_y += dy * c + dx * s;
            }
        }

        if special & TELSP_SameHeight != 0 {
            new_z += (*thing).z - (*thing).floorz;
        } else if (*thing).flags & MF_MISSILE != 0 {
            new_z += (*thing).origheight;
        }

        if !P_TeleportMove(thing, new_x, new_y, new_z) {
            return false;
        }

        if !player.is_null() {
            (*player).viewheight = (*player).std_viewheight;
            (*player).viewz = (*player).std_viewheight;
            (*player).deltaviewheight = 0.0;
        }

        let is_displayed = player == players[displayplayer as usize];

        /* --- Momentum handling --- */

        if (*thing).flags & MF_MISSILE != 0 {
            (*thing).mom.x = (*thing).speed * M_Cos(new_ang);
            (*thing).mom.y = (*thing).speed * M_Sin(new_ang);
        } else if special & TELSP_SameSpeed != 0 {
            // we need to rotate the momentum vector
            let mom_ang = new_ang.wrapping_sub((*thing).angle);

            let s = M_Sin(mom_ang);
            let c = M_Cos(mom_ang);

            let mx = (*thing).mom.x;
            let my = (*thing).mom.y;

            (*thing).mom.x = mx * c - my * s;
            (*thing).mom.y = my * c + mx * s;
        } else if !player.is_null() {
            // don't move for a bit
            (*thing).reactiontime = (*def).delay;

            // -ES- 1998/10/29 Start the fading
            if telept_effect != 0 && is_displayed {
                R_StartFading(0, ((*def).delay * 5) / 2);
            }

            (*thing).mom.x = 0.0;
            (*thing).mom.y = 0.0;
            (*thing).mom.z = 0.0;

            (*player).actual_speed = 0.0;
        }

        (*thing).angle = new_ang;

        if !currmobj.is_null() && special & (TELSP_Relative | TELSP_SameAbsDir | TELSP_Rotate) == 0
        {
            (*thing).vertangle = (*currmobj).vertangle;
        }

        /* --- Spawning teleport fog (source and/or dest) --- */

        if special & TELSP_Silent == 0 {
            if !(*def).inspawnobj.is_null() {
                spawn_fog(oldx, oldy, oldz, (*def).inspawnobj);
            }

            if !(*def).outspawnobj.is_null() {
                //
                // -ACB- 1998/09/06 Switched 40 to 20. This by my records is
                //                  the original setting.
                //
                // -ES- 1998/10/29 When fading, we don't want to see the fog.
                //
                let fog = spawn_fog(
                    new_x + 20.0 * M_Cos((*thing).angle),
                    new_y + 20.0 * M_Sin((*thing).angle),
                    new_z,
                    (*def).outspawnobj,
                );

                if is_displayed && telept_flash == 0 {
                    (*fog).visibility = INVISIBLE;
                    (*fog).vis_target = INVISIBLE;
                }
            }
        }
    }

    true
}

/// Twice in `EV_Teleport`.
///
/// # Safety
///
/// The definition must exist.
unsafe fn spawn_fog(x: f32, y: f32, z: f32, r#type: *const mobjtype_c) -> *mut mobj_t {
    // SAFETY: the new object exists
    unsafe {
        let fog = P_MobjCreateObject(x, y, z, r#type);

        // never use this object as a teleport destination
        (*fog).extendedflags |= EF_NEVERTARGET;

        let chase_state = (*(*fog).info).chase_state;
        if chase_state != 0 {
            P_SetMobjStateDeferred(fog, chase_state, 0);
        }
        fog
    }
}
