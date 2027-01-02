//! EDGE Switch Handling Code
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_switch.cc`.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::cell::RefCell;
use std::ffi::{c_char, c_int};
use std::ptr;

use crate::bridge::I_Error;
use crate::play::constants::{
    BWH_Bottom, BWH_Middle, BWH_None, BWH_Top, ILF_Null, INS_Texture, SNCAT_Level,
};
use crate::play::cpp::{S_StartFX, W_ImageLookup, bridge_switch, bridge_switch_count};
use crate::play::ddf::line::LINSP_SwitchSeparate;
use crate::play::ddf::sfx_t;
use crate::play::layout;
use crate::play::opaque::image_c;
use crate::play::p_setup::{lines, numlines};
use crate::play::r_defs::{line_t, surface_t};

// `bwhere_e` in cpp/src/p_spec.h

/// The name of a lump, with a zero at the end.
type lumpname_c = [c_char; 10];

/// The images of a switch, from `cpp/ddf/switch.h`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct switchdef_c {
    pub name: *mut c_char,
    pub on_name: lumpname_c,
    pub off_name: lumpname_c,
    pub on_sfx: *mut sfx_t,
    pub off_sfx: *mut sfx_t,
    pub time: c_int,
    pub cache: [*const image_c; 2],
}

/// A switch which goes back to its first image.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct button_t {
    pub line: *mut line_t,
    pub r#where: c_int,
    pub bimage: *const image_c,
    pub btimer: c_int,
    pub off_sound: *mut sfx_t,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout.cc.
layout!(switchdef_c: 72 {
    name: 0,
    on_name: 8,
    off_name: 18,
    on_sfx: 32,
    off_sfx: 40,
    time: 48,
    cache: 56,
});
layout!(button_t: 40 {
    line: 0,
    r#where: 8,
    bimage: 16,
    btimer: 24,
    off_sound: 32,
});

thread_local! {
    /// Only the main thread plays.  Savegames have pointers to these buttons, so
    /// each one has its own memory, from `Box::into_raw`.
    static ACTIVE_BUTTONS: RefCell<Vec<*mut button_t>> = const { RefCell::new(Vec::new()) };
}

const NO_BUTTON: button_t = button_t {
    line: ptr::null_mut(),
    r#where: BWH_None,
    bimage: ptr::null(),
    btimer: 0,
    off_sound: ptr::null_mut(),
};

/// # Safety
///
/// Images and switches must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_InitSwitchList() {
    // only called at game initialization.

    // SAFETY: the switches with these numbers exist
    unsafe {
        for i in 0..bridge_switch_count() {
            let sw = bridge_switch(i);

            (*sw).cache = [
                W_ImageLookup((&raw const (*sw).on_name).cast(), INS_Texture, ILF_Null),
                W_ImageLookup((&raw const (*sw).off_name).cast(), INS_Texture, ILF_Null),
            ];
        }
    }
}

/// Start a button counting down till it turns off.
fn StartButton(sw: &switchdef_c, line: *mut line_t, w: c_int, image: *const image_c) {
    // See if button is already pressed
    if P_ButtonIsPressed(line) {
        return;
    }

    let button = button_t {
        line,
        r#where: w,
        bimage: image,
        btimer: sw.time,
        off_sound: sw.off_sfx,
    };

    let unused = ACTIVE_BUTTONS.with_borrow(|buttons| {
        // SAFETY: the buttons in the list exist
        buttons
            .iter()
            .find(|b| unsafe { (***b).btimer == 0 })
            .copied()
    });
    let b = unused.unwrap_or_else(|| new_button());

    // SAFETY: it is in the list
    unsafe { *b = button };
}

/// Function that changes wall texture.
/// Tell it if switch is ok to use again.
///
/// -KM- 1998/09/01 All switches referencing a certain tag are switched
///
/// # Safety
///
/// The level must be loaded, and the line must be part of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ChangeSwitchTexture(
    line: *mut line_t,
    useAgain: bool,
    specials: c_int,
    noSound: bool,
) {
    let mut noSound = noSound;

    // SAFETY: the lines exist, and each one has a front side
    unsafe {
        for j in 0..numlines as usize {
            let other = lines.add(j);

            if line != other
                && ((*line).tag == 0
                    || (*line).tag != (*other).tag
                    || specials & LINSP_SwitchSeparate != 0
                    || (useAgain
                        && !(*line).special.is_null()
                        && (*line).special != (*other).special))
            {
                continue;
            }

            let side = (*other).side[0];

            let sfx_origin = &raw mut (*(*other).frontsector).sfx_origin;

            // Note: reverse order, give priority to newer switches.
            for i in (0..bridge_switch_count()).rev() {
                let sw = *bridge_switch(i);

                if sw.cache[0].is_null() && sw.cache[1].is_null() {
                    continue;
                }

                let parts: [(c_int, *mut surface_t); 3] = [
                    (BWH_Top, &raw mut (*side).top),
                    (BWH_Middle, &raw mut (*side).middle),
                    (BWH_Bottom, &raw mut (*side).bottom),
                ];

                // some like it both ways...
                let found = (0..2).find_map(|k| {
                    let part = parts.iter().find(|(_, part)| sw.cache[k] == (**part).image);
                    part.map(|&(pos, part)| (k, pos, part))
                });
                let Some((k, pos, part)) = found else {
                    continue;
                };
                (*part).image = sw.cache[k ^ 1];

                // -KM- 98/07/31 Implement sounds
                if !noSound && !sw.on_sfx.is_null() {
                    S_StartFX(sw.on_sfx, SNCAT_Level, sfx_origin, 0);
                    noSound = true;
                }

                if useAgain {
                    StartButton(&sw, other, pos, sw.cache[k]);
                }

                break;
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn P_ClearButtons() {
    for button in ACTIVE_BUTTONS.take() {
        // SAFETY: `new_button` made it, and it is no longer in the list
        drop(unsafe { Box::from_raw(button) });
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn P_ButtonIsPressed(ld: *const line_t) -> bool {
    ACTIVE_BUTTONS.with_borrow(|buttons| {
        // SAFETY: the buttons in the list exist
        buttons
            .iter()
            .any(|&b| unsafe { (*b).btimer > 0 && ptr::eq((*b).line, ld) })
    })
}

/// # Safety
///
/// The lines of all buttons must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_UpdateButtons() {
    // The list is not borrowed while C++ is called.
    for i in 0..button_count() {
        let b = button_at(i);

        // SAFETY: the button is in the list, and for its line see above
        unsafe {
            if (*b).btimer == 0 {
                continue;
            }

            (*b).btimer -= 1;

            if (*b).btimer == 0 {
                let side = (*(*b).line).side[0];
                match (*b).r#where {
                    BWH_Top => (*side).top.image = (*b).bimage,
                    BWH_Middle => (*side).middle.image = (*b).bimage,
                    BWH_Bottom => (*side).bottom.image = (*b).bimage,
                    _ => I_Error("INTERNAL ERROR: bwhere is BWH_None!\n"),
                }

                if !(*b).off_sound.is_null() {
                    let sfx_origin = &raw mut (*(*(*b).line).frontsector).sfx_origin;
                    S_StartFX((*b).off_sound, SNCAT_Level, sfx_origin, 0);
                }

                *b = NO_BUTTON;
            }
        }
    }
}

/// Adds a button which is not in use.
#[unsafe(no_mangle)]
pub extern "C" fn new_button() -> *mut button_t {
    let button = Box::into_raw(Box::new(NO_BUTTON));
    ACTIVE_BUTTONS.with_borrow_mut(|buttons| buttons.push(button));
    button
}

/// The number of buttons, with those which are not in use (`btimer == 0`).
#[unsafe(no_mangle)]
pub extern "C" fn button_count() -> c_int {
    ACTIVE_BUTTONS.with_borrow(Vec::len) as c_int
}

/// The button with this index.  Null if there is none.
#[unsafe(no_mangle)]
pub extern "C" fn button_at(index: c_int) -> *mut button_t {
    let button = |buttons: &Vec<_>| buttons.get(usize::try_from(index).ok()?).copied();
    ACTIVE_BUTTONS
        .with_borrow(button)
        .unwrap_or(ptr::null_mut())
}
