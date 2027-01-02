//! Font definitions.
//!
//! The same as in `cpp/ddf/font.h`, where the comments are until no C++ code uses
//! them any more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types)]

use std::ffi::c_int;

use crate::play::ddf::strent_c;
use crate::play::layout;

#[repr(C)]
pub struct fontdef_c {
    pub name: strent_c,
    pub r#type: c_int,
    pub patches: *mut fontpatch_c,
    pub missing_patch: strent_c,
    pub image_name: strent_c,
}

/// A range of characters, in a linked list.
#[repr(C)]
pub struct fontpatch_c {
    pub next: *mut fontpatch_c,
    pub char1: c_int,
    pub char2: c_int,
    pub patch1: strent_c,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(fontdef_c: 40 {
    name: 0,
    r#type: 8,
    patches: 16,
    missing_patch: 24,
    image_name: 32,
});
layout!(fontpatch_c: 24 {
    next: 0,
    char1: 8,
    char2: 12,
    patch1: 16,
});
