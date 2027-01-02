//! Colourmap definitions.
//!
//! The same as in `cpp/ddf/colormap.h`, where the comments are until no C++ code uses
//! them any more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types)]

use std::ffi::{c_int, c_uint, c_void};

use crate::play::ddf::{lumpname_c, strent_c};
use crate::play::layout;

#[repr(C)]
pub struct colourmap_c {
    pub name: strent_c,
    pub lump_name: lumpname_c,
    pub start: c_int,
    pub length: c_int,
    pub special: c_int,
    pub gl_colour: c_uint,
    pub font_colour: c_uint,
    pub cache: *mut u8,
    pub analysis: *mut c_void,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(colourmap_c: 56 {
    name: 0,
    lump_name: 8,
    start: 20,
    length: 24,
    special: 28,
    gl_colour: 32,
    font_colour: 36,
    cache: 40,
    analysis: 48,
});
