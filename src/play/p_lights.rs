//! EDGE Sector Lighting Code
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_lights.cc`.

// -KM- 1998/09/27 Lights generalised for ddf

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::c_int;
use std::ptr;

use crate::play::constants::SNCAT_Level;
use crate::play::cpp::{S_StartFX, S_StopFX};
use crate::play::ddf::line::{
    LITE_Fade, LITE_FireFlicker, LITE_Flash, LITE_Glow, LITE_None, LITE_Set, LITE_Strobe,
    lightdef_c,
};
use crate::play::ddf::sfx_t;
use crate::play::layout;
use crate::play::p_setup::{numsectors, sectors};
use crate::play::p_spec::{P_FindMinSurroundingLight, P_GetNextSector};
use crate::play::p_tick::leveltime;
use crate::play::r_defs::sector_t;
use crate::random::{M_Random, M_RandomTest};

// `lighttype_e` in cpp/ddf/line.h

/// A light effect of a sector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct light_t {
    pub r#type: *const lightdef_c,
    pub sector: *mut sector_t,
    pub count: c_int,
    pub minlight: c_int,
    pub maxlight: c_int,
    pub direction: c_int,
    pub fade_count: c_int,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout.cc.
layout!(light_t: 40 {
    r#type: 0,
    sector: 8,
    count: 16,
    minlight: 20,
    maxlight: 24,
    direction: 28,
    fade_count: 32,
});

thread_local! {
    /// Only the main thread plays.  C++ has pointers to these lights, so each
    /// one has its own memory, from `Box::into_raw`.
    static ACTIVE_LIGHTS: RefCell<Vec<*mut light_t>> = const { RefCell::new(Vec::new()) };
}

/// GENERALISED LIGHT
///
/// -AJA- 2000/09/20: added FADE type.
///
/// # Safety
///
/// The light, its type and its sector must exist.
unsafe fn DoLight(light: *mut light_t) {
    // SAFETY: see above
    let light = unsafe { &mut *light };

    if light.count == 0 {
        return;
    }

    // SAFETY: see above
    let (r#type, lightlevel) = unsafe { (&*light.r#type, &mut (*light.sector).props.lightlevel) };

    if r#type.r#type == LITE_None {
        return;
    }
    light.count -= 1;
    if light.count != 0 {
        return;
    }

    // Flashing lights
    match r#type.r#type {
        LITE_Set => {
            // count is 0, i.e. this light is now disabled
            *lightlevel = light.maxlight;
        }

        LITE_Fade => {
            let diff = light.maxlight - light.minlight;

            if diff.abs() < r#type.step {
                // count is 0, i.e. this light is now disabled
                *lightlevel = light.maxlight;
                return;
            }

            // step towards the target light level
            if diff < 0 {
                light.minlight -= r#type.step;
            } else {
                light.minlight += r#type.step;
            }

            *lightlevel = light.minlight;
            light.count = r#type.brighttime;
        }

        LITE_Flash => {
            // Dark
            if M_RandomTest(r#type.chance) {
                *lightlevel = light.minlight;
                light.count = r#type.darktime;
            } else {
                *lightlevel = light.maxlight;
                light.count = r#type.brighttime;
            }
        }

        LITE_Strobe => {
            if *lightlevel == light.maxlight {
                // Go dark
                *lightlevel = light.minlight;
                light.count = r#type.darktime;
            } else {
                // Go Bright
                *lightlevel = light.maxlight;
                light.count = r#type.brighttime;
            }
        }

        LITE_Glow => {
            if light.direction == -1 {
                // Go dark
                *lightlevel -= r#type.step;
                if *lightlevel <= light.minlight {
                    *lightlevel = light.minlight;
                    light.count = r#type.brighttime;
                    light.direction = 1;
                } else {
                    light.count = r#type.darktime;
                }
            } else {
                // Go Bright
                *lightlevel += r#type.step;
                if *lightlevel >= light.maxlight {
                    *lightlevel = light.maxlight;
                    light.count = r#type.darktime;
                    light.direction = -1;
                } else {
                    light.count = r#type.brighttime;
                }
            }
        }

        LITE_FireFlicker => {
            // -ES- 2000/02/13 Changed this to original DOOM style flicker
            let amount = (M_Random() & 7) * r#type.step;

            if *lightlevel - amount < light.minlight {
                *lightlevel = light.minlight;
                light.count = r#type.darktime;
            } else {
                *lightlevel = light.maxlight - amount;
                light.count = r#type.brighttime;
            }
        }

        _ => {}
    }
}

/// TURN LINE'S TAG LIGHTS ON
///
/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn EV_LightTurnOn(tag: c_int, bright: c_int) {
    // As in C++, the level found for one sector is also used for the next ones.
    let mut bright = bright;

    // SAFETY: the sectors and their lines exist
    unsafe {
        for i in 0..numsectors as usize {
            let sector = sectors.add(i);

            if (*sector).tag != tag {
                continue;
            }
            // bright == 0 means to search for highest light level
            // surrounding sector
            if bright == 0 {
                for j in 0..(*sector).linecount as usize {
                    let templine = *(*sector).lines.add(j);

                    let temp = P_GetNextSector(templine, sector, false);

                    if temp.is_null() {
                        continue;
                    }

                    if (*temp).props.lightlevel > bright {
                        bright = (*temp).props.lightlevel;
                    }
                }
            }
            (*sector).props.lightlevel = bright;
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn P_DestroyAllLights() {
    for light in ACTIVE_LIGHTS.take() {
        // SAFETY: `P_NewLight` made it, and it is no longer in the list
        drop(unsafe { Box::from_raw(light) });
    }
}

/// Allocate and link in light.
///
/// All its values are 0.  In C++ they were not set.
#[unsafe(no_mangle)]
pub extern "C" fn P_NewLight() -> *mut light_t {
    let light = Box::into_raw(Box::new(light_t {
        r#type: ptr::null(),
        sector: ptr::null_mut(),
        count: 0,
        minlight: 0,
        maxlight: 0,
        direction: 0,
        fade_count: 0,
    }));
    ACTIVE_LIGHTS.with_borrow_mut(|lights| lights.push(light));
    light
}

/// The number of lights, for savegames.
#[unsafe(no_mangle)]
pub extern "C" fn light_count() -> c_int {
    ACTIVE_LIGHTS.with_borrow(Vec::len) as c_int
}

/// The light with this index, for savegames.  Null if there is none.
#[unsafe(no_mangle)]
pub extern "C" fn light_at(index: c_int) -> *mut light_t {
    let light = |lights: &Vec<_>| lights.get(usize::try_from(index).ok()?).copied();
    ACTIVE_LIGHTS.with_borrow(light).unwrap_or(ptr::null_mut())
}

/// # Safety
///
/// The sector and the definition must exist until [`P_DestroyAllLights`] is
/// called.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn EV_Lights(sec: *mut sector_t, r#type: *const lightdef_c) -> bool {
    // check if a light effect already is running on this sector.
    let running = ACTIVE_LIGHTS.with_borrow(|lights| {
        // SAFETY: the lights in the list exist
        let found =
            |light: &&*mut light_t| unsafe { (***light).count == 0 || (***light).sector == sec };
        lights.iter().find(found).copied()
    });

    // didn't already exist, create a new one
    let light = running.unwrap_or_else(|| P_NewLight());

    // SAFETY: the light is in the list, and for the others see above
    unsafe {
        let kind = &*r#type;
        let lightlevel = (*sec).props.lightlevel;

        (*light).r#type = r#type;
        (*light).sector = sec;
        (*light).direction = -1;

        match kind.r#type {
            LITE_Set | LITE_Fade => {
                (*light).minlight = lightlevel;
                (*light).maxlight = kind.level;
                (*light).count = kind.brighttime;
            }

            _ => {
                (*light).minlight = P_FindMinSurroundingLight(sec, lightlevel);
                (*light).maxlight = lightlevel;
                (*light).count = if kind.sync != 0 {
                    (leveltime % kind.sync) + 1
                } else {
                    kind.darktime
                };

                // -AJA- 2009/10/26: DOOM compatibility
                if kind.r#type == LITE_Strobe && (*light).minlight == (*light).maxlight {
                    (*light).minlight = 0;
                }
            }
        }
    }

    true
}

/// Executes all light effects of this tic
/// Lights are quite simple to handle, since they never destroy
/// themselves. Therefore, we do not need to bother about stuff like
/// removal queues
///
/// # Safety
///
/// The sectors and definitions of all lights must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RunLights() {
    ACTIVE_LIGHTS.with_borrow(|lights| {
        for &light in lights {
            // SAFETY: see above.  This calls no C++, so the list cannot change.
            unsafe { DoLight(light) };
        }
    });
}

//----------------------------------------------------------------------------
//  AMBIENT SOUND CODE
//----------------------------------------------------------------------------

const SECSFX_TIME: c_int = 7; // every 7 tics (i.e. 5 times per second)

#[derive(Clone, Copy)]
struct ambientsfx_c {
    sector: *mut sector_t,

    sfx: *mut sfx_t,

    /// tics to go before next update
    count: c_int,
}

thread_local! {
    static ACTIVE_AMBIENTS: RefCell<VecDeque<ambientsfx_c>> =
        const { RefCell::new(VecDeque::new()) };
}

/// # Safety
///
/// The sector and the sound must exist until [`P_DestroyAllAmbientSFX`] is
/// called.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_AddAmbientSFX(sec: *mut sector_t, sfx: *mut sfx_t) {
    let ambient = ambientsfx_c {
        sector: sec,
        sfx,
        count: SECSFX_TIME,
    };
    ACTIVE_AMBIENTS.with_borrow_mut(|ambients| ambients.push_back(ambient));
}

/// # Safety
///
/// The sectors must still exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_DestroyAllAmbientSFX() {
    while let Some(amb) = ACTIVE_AMBIENTS.with_borrow_mut(VecDeque::pop_front) {
        // SAFETY: see above
        unsafe { S_StopFX(&raw mut (*amb.sector).sfx_origin) };
    }
}

/// # Safety
///
/// The sectors and sounds must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RunAmbientSFX() {
    let count = ACTIVE_AMBIENTS.with_borrow(VecDeque::len);
    for i in 0..count {
        let due = ACTIVE_AMBIENTS.with_borrow_mut(|ambients| {
            let amb = ambients.get_mut(i)?;
            if amb.count > 0 {
                amb.count -= 1;
                return None;
            }
            amb.count = SECSFX_TIME;
            Some(*amb)
        });
        if let Some(amb) = due {
            // SAFETY: see above
            unsafe {
                S_StartFX(amb.sfx, SNCAT_Level, &raw mut (*amb.sector).sfx_origin, 0);
            }
        }
    }
}
