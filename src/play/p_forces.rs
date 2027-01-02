//! EDGE Sector Forces (wind / current / points)
//!
//! Based on code from PrBoom:
//!
//! PrBoom a Doom port merged with LxDoom and LSDLDoom
//! based on BOOM, a modified and improved DOOM engine
//! Copyright (C) 1999 by
//! id Software, Chi Hoang, Lee Killough, Jim Flynn, Rand Phares, Ty Halderman
//! Copyright (C) 1999-2000 by
//! Jess Haas, Nicolas Kalkhof, Colin Phipps, Florian Schulze
//!
//! A translation of `cpp/src/p_forces.cc`.

#![allow(non_camel_case_types, non_snake_case)]

use std::cell::RefCell;
use std::ffi::{c_int, c_void};

use crate::m_math::vec2_t;
use crate::play::ddf::thing::{HF_POINT_FORCE, HF_PUSHABLE, MF_NOCLIP};
use crate::play::p_blockmap::P_BlockThingsIterator;
use crate::play::p_maputl::P_ApproxDistance_2D;
use crate::play::p_mobj::mobj_t;
use crate::play::p_sight::P_CheckSightToPoint;
use crate::play::r_defs::{sector_t, vec3_t};

const PUSH_FACTOR: f32 = 64.0; // should be 128 ??

/// From cpp/src/dm_data.h.
const MSF_PUSH: c_int = 0x0200;

#[derive(Clone, Copy)]
struct force_t {
    is_point: bool,
    is_wind: bool,

    point: vec3_t,

    radius: f32,
    magnitude: f32,

    /// wind/current
    mag: vec2_t,

    /// the affected sector
    sector: *mut sector_t,
}

thread_local! {
    /// Only the main thread plays.
    static ACTIVE_FORCES: RefCell<Vec<force_t>> = const { RefCell::new(Vec::new()) };
}

/// # Safety
///
/// The sector of the force and the object must exist.
unsafe fn WindCurrentForce(f: &force_t, mo: *mut mobj_t) {
    // SAFETY: both exist, and so do the extrafloors of the sector
    unsafe {
        let z1 = (*mo).z;
        let z2 = z1 + (*mo).height;

        let sec = f.sector;

        // NOTE: assumes that BOOM's [242] linetype was used
        let liquid = (*sec).bottom_liq;
        let ef = if liquid.is_null() {
            (*sec).bottom_ef
        } else {
            liquid
        };

        let mut qty = 0.5;

        if f.is_wind {
            if !ef.is_null() && z2 < (*ef).bottom_h {
                return;
            }

            if z1
                > (if ef.is_null() {
                    (*sec).f_h
                } else {
                    (*ef).bottom_h
                }) + 2.0
            {
                qty = 1.0;
            }
        } else {
            // Current
            if z1
                > (if ef.is_null() {
                    (*sec).f_h
                } else {
                    (*ef).bottom_h
                }) + 2.0
            {
                return;
            }

            if z2
                < (if ef.is_null() {
                    (*sec).c_h
                } else {
                    (*ef).bottom_h
                })
            {
                qty = 1.0;
            }
        }

        (*mo).mom.x += qty * f.mag.x;
        (*mo).mom.y += qty * f.mag.y;
    }
}

/// `dataptr` is the force, which was the global `tm_force` in C++.
extern "C" fn PIT_PushThing(mo: *mut mobj_t, dataptr: *mut c_void) -> bool {
    // SAFETY: `DoForce` gives the address of its force, and the iterator gives
    // objects which exist
    unsafe {
        let tm_force = *dataptr.cast::<force_t>();

        if (*mo).hyperflags & HF_PUSHABLE == 0 {
            return true;
        }

        if (*mo).flags & MF_NOCLIP != 0 {
            return true;
        }

        let dx = (*mo).x - tm_force.point.x;
        let dy = (*mo).y - tm_force.point.y;

        let d_unit = P_ApproxDistance_2D(dx, dy);
        let dist = d_unit * 2.0 / tm_force.radius;

        if dist >= 2.0 {
            return true;
        }

        // don't apply the force through walls
        let point = tm_force.point;
        if !P_CheckSightToPoint(mo, point.x, point.y, point.z) {
            return true;
        }

        let speed = if dist >= 1.0 {
            2.0 - dist
        } else {
            1.0 / if 0.05 > dist { 0.05 } else { dist }
        };

        // the speed factor is squared, giving similar results to BOOM.
        // NOTE: magnitude is negative for PULL mode.
        let speed = tm_force.magnitude * speed * speed;

        (*mo).mom.x += speed * (dx / d_unit);
        (*mo).mom.y += speed * (dy / d_unit);
    }
    true
}

/// GENERALISED FORCE
///
/// # Safety
///
/// The sector of the force must exist.
unsafe fn DoForce(f: &mut force_t) {
    let sec = f.sector;

    // SAFETY: the sector exists, and its list only contains objects which exist
    unsafe {
        if (*sec).props.r#type & MSF_PUSH == 0 {
            return;
        }
        if f.is_point {
            let (x, y, r) = (f.point.x, f.point.y, f.radius);
            let force = (&raw mut *f).cast();

            P_BlockThingsIterator(x - r, y - r, x + r, y + r, PIT_PushThing, force);
        } else {
            // wind/current
            let mut nd = (*sec).touch_things;

            while !nd.is_null() {
                if (*(*nd).mo).hyperflags & HF_PUSHABLE != 0 {
                    WindCurrentForce(f, (*nd).mo);
                }
                nd = (*nd).sec_next;
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn P_DestroyAllForces() {
    ACTIVE_FORCES.with_borrow_mut(Vec::clear);
}

fn P_NewForce(force: force_t) {
    ACTIVE_FORCES.with_borrow_mut(|forces| forces.push(force));
}

/// # Safety
///
/// The sector must exist until [`P_DestroyAllForces`] is called.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_AddPointForce(sec: *mut sector_t, length: f32) {
    // SAFETY: the sector exists, and so does everything in its lists
    unsafe {
        // search for the point objects
        let mut sub = (*sec).subsectors;
        while !sub.is_null() {
            let mut mo = (*sub).thinglist;
            while !mo.is_null() {
                if (*mo).hyperflags & HF_POINT_FORCE != 0 {
                    P_NewForce(force_t {
                        is_point: true,
                        is_wind: false,
                        point: vec3_t {
                            x: (*mo).x,
                            y: (*mo).y,
                            z: (*mo).z + 28.0,
                        },
                        radius: length * 2.0,
                        magnitude: length * (*(*mo).info).speed / PUSH_FACTOR / 24.0,
                        mag: vec2_t::default(),
                        sector: sec,
                    });
                }
                mo = (*mo).snext;
            }
            sub = (*sub).sec_next;
        }
    }
}

/// # Safety
///
/// The sector must exist until [`P_DestroyAllForces`] is called.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_AddSectorForce(
    sec: *mut sector_t,
    is_wind: bool,
    x_mag: f32,
    y_mag: f32,
) {
    P_NewForce(force_t {
        is_point: false,
        is_wind,
        point: vec3_t {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        radius: 0.0,
        magnitude: 0.0,
        mag: vec2_t {
            x: x_mag / PUSH_FACTOR,
            y: y_mag / PUSH_FACTOR,
        },
        sector: sec,
    });
}

/// Executes all force effects for the current tic.
///
/// # Safety
///
/// The sectors of all forces must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RunForces() {
    // The list is not borrowed while C++ is called.
    let mut i = 0;
    while let Some(mut force) = ACTIVE_FORCES.with_borrow(|forces| forces.get(i).copied()) {
        // SAFETY: see above
        unsafe { DoForce(&mut force) };
        i += 1;
    }
}
