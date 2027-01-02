//! Animation definitions.
//!
//! The same as in `cpp/ddf/anim.h`, where the comments are until no C++ code uses
//! them any more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types)]

use std::ffi::c_int;

use crate::play::ddf::{array_c, lumpname_c, strent_c};
use crate::play::layout;

#[repr(C)]
pub struct animdef_c {
    pub name: strent_c,
    pub r#type: c_int,
    pub pics: array_c,
    pub startname: lumpname_c,
    pub endname: lumpname_c,
    pub speed: c_int,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(animdef_c: 80 {
    name: 0,
    r#type: 8,
    pics: 16,
    startname: 56,
    endname: 66,
    speed: 76,
});
