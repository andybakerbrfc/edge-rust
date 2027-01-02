//! Image definitions.
//!
//! The same as in `cpp/ddf/image.h`, where the comments are until no C++ code uses
//! them any more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types)]

use std::ffi::{c_int, c_uint};

use crate::play::ddf::strent_c;
use crate::play::layout;

#[repr(C)]
pub struct imagedef_c {
    pub name: strent_c,
    pub belong: c_int,
    pub r#type: c_int,
    pub colour: c_uint,
    pub builtin: c_int,
    pub info: strent_c,
    pub format: c_int,
    pub special: c_int,
    pub x_offset: c_int,
    pub y_offset: c_int,
    pub fix_trans: c_int,
    pub scale: f32,
    pub aspect: f32,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(imagedef_c: 64 {
    name: 0,
    belong: 8,
    r#type: 12,
    colour: 16,
    builtin: 20,
    info: 24,
    format: 32,
    special: 36,
    x_offset: 40,
    y_offset: 44,
    fix_trans: 48,
    scale: 52,
    aspect: 56,
});
