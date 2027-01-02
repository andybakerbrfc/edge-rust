//! Thing definitions: states.
//!
//! The same as in `cpp/ddf/states.h`, where the comments are until no C++ code uses them any
//! more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types, non_upper_case_globals)]

use std::ffi::{c_char, c_int, c_void};

use crate::play::ddf::strent_c;
use crate::play::ddf::thing::{label_offset_c, mobjtype_c};
use crate::play::layout;
use crate::play::p_mobj::mobj_t;

// `state_frame_flag_e`

pub const SFF_Weapon: c_int = 1;
pub const SFF_Model: c_int = 2;
pub const SFF_Unmapped: c_int = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct state_t {
    pub sprite: i16,
    pub frame: i16,
    pub bright: i16,
    pub flags: i16,
    pub tics: c_int,
    pub model_frame: *const c_char,
    pub label: *const c_char,
    pub action: Option<unsafe extern "C" fn(*mut mobj_t)>,
    pub action_par: *mut c_void,
    pub nextstate: c_int,
    pub jumpstate: c_int,
}

/// The parameter of the action BECOME, from `cpp/ddf/main.h`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct act_become_info_t {
    pub info: *const mobjtype_c,
    pub info_ref: strent_c,
    pub start: label_offset_c,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(state_t: 56 {
    sprite: 0,
    frame: 2,
    bright: 4,
    flags: 6,
    tics: 8,
    model_frame: 16,
    label: 24,
    action: 32,
    action_par: 40,
    nextstate: 48,
    jumpstate: 52,
});
layout!(act_become_info_t: 32 {
    info: 0,
    info_ref: 8,
    start: 16,
});
