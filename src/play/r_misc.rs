//! EDGE Rendering Main Stuff
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! The part of `cpp/src/r_misc.cc` which the simulation needs, and `root_node` from
//! `r_render.cc`.

#![allow(non_snake_case, non_upper_case_globals)]

use std::ffi::{c_int, c_uint};

use crate::m_math::{M_ATan, M_Sin, angle_t};
use crate::play::constants::{ANG90, ANG180, ANG270, NF_V5_SUBSECTOR};
use crate::play::p_maputl::P_PointOnDivlineSide;
use crate::play::p_setup::{nodes, subsectors};
use crate::play::r_defs::{region_properties_t, subsector_t};

/// increment every time a check is made
#[unsafe(no_mangle)]
pub static mut validcount: c_int = 1;

#[unsafe(no_mangle)]
pub static mut root_node: c_uint = 0;

/// To get a global angle from cartesian coordinates,
/// the coordinates are flipped until they are in
/// the first octant of the coordinate system, then
/// the y (<=x) is scaled and divided by x to get a
/// tangent (slope) value which is looked up in the
/// tantoangle[] table.
#[unsafe(no_mangle)]
pub extern "C" fn R_PointToAngle(x1: f32, y1: f32, x: f32, y: f32) -> angle_t {
    let x = x - x1;
    let y = y - y1;

    if x == 0.0 && y == 0.0 {
        return 0;
    }

    if x >= 0.0 {
        if y >= 0.0 {
            if x > y {
                // octant 0
                M_ATan(y / x)
            } else {
                // octant 1
                (ANG90 - 1).wrapping_sub(M_ATan(x / y))
            }
        } else {
            let y = -y;

            if x > y {
                // octant 8
                // -ACB- 1999/09/27 Fixed MSVC Compiler warning
                0_u32.wrapping_sub(M_ATan(y / x))
            } else {
                // octant 7
                ANG270.wrapping_add(M_ATan(x / y))
            }
        }
    } else {
        let x = -x;

        if y >= 0.0 {
            if x > y {
                // octant 3
                (ANG180 - 1).wrapping_sub(M_ATan(y / x))
            } else {
                // octant 2
                ANG90.wrapping_add(M_ATan(x / y))
            }
        } else {
            let y = -y;

            if x > y {
                // octant 4
                ANG180.wrapping_add(M_ATan(y / x))
            } else {
                // octant 5
                (ANG270 - 1).wrapping_sub(M_ATan(x / y))
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn R_PointToDist(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let mut dx = (x2 - x1).abs();
    let mut dy = (y2 - y1).abs();

    if dx == 0.0 {
        return dy;
    } else if dy == 0.0 {
        return dx;
    }

    if dy > dx {
        (dx, dy) = (dy, dx);
    }

    let angle = M_ATan(dy / dx).wrapping_add(ANG90);

    // use as cosine
    dx / M_Sin(angle)
}

/// # Safety
///
/// A level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn R_PointInSubsector(x: f32, y: f32) -> *mut subsector_t {
    // SAFETY: the children of a node are checked when the level is loaded
    unsafe {
        let mut nodenum = root_node;

        while nodenum & NF_V5_SUBSECTOR == 0 {
            let node = nodes.add(nodenum as usize);
            let side = P_PointOnDivlineSide(x, y, &(*node).div);
            nodenum = (*node).children[side as usize];
        }

        subsectors.add((nodenum & !NF_V5_SUBSECTOR) as usize)
    }
}

/// # Safety
///
/// `sub` must be a subsector of a valid level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn R_PointGetProps(
    sub: *mut subsector_t,
    z: f32,
) -> *mut region_properties_t {
    // SAFETY: the extrafloors of a sector are valid until the level ends
    unsafe {
        let sector = (*sub).sector;

        // traverse extrafloors upwards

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

            // ignore liquids in the middle of THICK solids, or below real
            // floor or above real ceiling
            //
            if (*C).bottom_h < floor_h || (*C).bottom_h > (*sector).c_h {
                continue;
            }

            if z < (*C).top_h {
                return (*C).p;
            }

            floor_h = (*C).top_h;
        }

        // extrafloors were exhausted, must be top area
        (*sector).p
    }
}
