//! Level definitions.
//!
//! The same as in `cpp/ddf/level.h`, where the comments are until no C++ code uses
//! them any more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types)]

use std::ffi::{c_int, c_uint};

use crate::play::ddf::colormap::colourmap_c;
use crate::play::ddf::game::gamedef_c;
use crate::play::ddf::{array_c, lumpname_c, strent_c};
use crate::play::layout;

#[repr(C)]
pub struct map_finaledef_c {
    pub text: strent_c,
    pub text_back: lumpname_c,
    pub text_flat: lumpname_c,
    pub text_speed: f32,
    pub text_wait: c_uint,
    pub text_colmap: *const colourmap_c,
    pub pics: array_c,
    pub picwait: c_uint,
    pub docast: bool,
    pub dobunny: bool,
    pub music: c_int,
}

#[repr(C)]
pub struct mapdef_c {
    pub name: strent_c,
    pub description: strent_c,
    pub namegraphic: lumpname_c,
    pub lump: lumpname_c,
    pub sky: lumpname_c,
    pub surround: lumpname_c,
    pub music: c_int,
    pub partime: c_int,
    pub episode: *mut gamedef_c,
    pub episode_name: strent_c,
    pub force_on: c_int,
    pub force_off: c_int,
    pub nextmapname: lumpname_c,
    pub secretmapname: lumpname_c,
    pub autotag: c_int,
    pub wistyle: c_int,
    pub f_pre: map_finaledef_c,
    pub f_end: map_finaledef_c,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(map_finaledef_c: 104 {
    text: 0,
    text_back: 8,
    text_flat: 18,
    text_speed: 28,
    text_wait: 32,
    text_colmap: 40,
    pics: 48,
    picwait: 88,
    docast: 92,
    dobunny: 93,
    music: 96,
});
layout!(mapdef_c: 328 {
    name: 0,
    description: 8,
    namegraphic: 16,
    lump: 26,
    sky: 36,
    surround: 46,
    music: 56,
    partime: 60,
    episode: 64,
    episode_name: 72,
    force_on: 80,
    force_off: 84,
    nextmapname: 88,
    secretmapname: 98,
    autotag: 108,
    wistyle: 112,
    f_pre: 120,
    f_end: 224,
});
