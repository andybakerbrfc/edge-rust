//! Style definitions.
//!
//! The same as in `cpp/ddf/style.h`, where the comments are until no C++ code uses
//! them any more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types)]

use std::ffi::{c_int, c_uint};

use crate::play::ddf::colormap::colourmap_c;
use crate::play::ddf::font::fontdef_c;
use crate::play::ddf::{sfx_t, strent_c};
use crate::play::layout;

#[repr(C)]
pub struct backgroundstyle_c {
    pub colour: c_uint,
    pub translucency: f32,
    pub image_name: strent_c,
    pub scale: f32,
    pub aspect: f32,
}

#[repr(C)]
pub struct textstyle_c {
    pub colmap: *const colourmap_c,
    pub translucency: f32,
    pub font: *mut fontdef_c,
    pub scale: f32,
    pub aspect: f32,
}

#[repr(C)]
pub struct soundstyle_c {
    pub begin: *mut sfx_t,
    pub end: *mut sfx_t,
    pub select: *mut sfx_t,
    pub back: *mut sfx_t,
    pub error: *mut sfx_t,
    pub r#move: *mut sfx_t,
    pub slider: *mut sfx_t,
}

#[repr(C)]
pub struct styledef_c {
    pub name: strent_c,
    pub bg: backgroundstyle_c,
    pub text: [textstyle_c; 4],
    pub sounds: soundstyle_c,
    pub special: c_int,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(backgroundstyle_c: 24 {
    colour: 0,
    translucency: 4,
    image_name: 8,
    scale: 16,
    aspect: 20,
});
layout!(textstyle_c: 32 {
    colmap: 0,
    translucency: 8,
    font: 16,
    scale: 24,
    aspect: 28,
});
layout!(soundstyle_c: 56 {
    begin: 0,
    end: 8,
    select: 16,
    back: 24,
    error: 32,
    r#move: 40,
    slider: 48,
});
layout!(styledef_c: 224 {
    name: 0,
    bg: 8,
    text: 32,
    sounds: 160,
    special: 216,
});
