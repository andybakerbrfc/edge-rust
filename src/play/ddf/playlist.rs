//! Playlist definitions.
//!
//! The same as in `cpp/ddf/playlist.h`, where the comments are until no C++ code uses
//! them any more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types)]

use std::ffi::c_int;

use crate::play::ddf::strent_c;
use crate::play::layout;

#[repr(C)]
pub struct pl_entry_c {
    pub number: c_int,
    pub r#type: c_int,
    pub infotype: c_int,
    pub info: strent_c,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(pl_entry_c: 24 {
    number: 0,
    r#type: 4,
    infotype: 8,
    info: 16,
});
