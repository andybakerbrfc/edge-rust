//! Sound definitions.
//!
//! The same as in `cpp/ddf/sfx.h`, where the comments are until no C++ code uses
//! them any more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types)]

use std::ffi::c_int;

use crate::play::ddf::{lumpname_c, sfx_t, strent_c};
use crate::play::layout;

#[repr(C)]
pub struct sfxdef_c {
    pub name: strent_c,
    pub lump_name: lumpname_c,
    pub file_name: strent_c,
    pub normal: sfx_t,
    pub singularity: c_int,
    pub priority: c_int,
    pub volume: f32,
    pub looping: bool,
    pub precious: bool,
    pub max_distance: f32,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(sfxdef_c: 64 {
    name: 0,
    lump_name: 8,
    file_name: 24,
    normal: 32,
    singularity: 40,
    priority: 44,
    volume: 48,
    looping: 52,
    precious: 53,
    max_distance: 56,
});
