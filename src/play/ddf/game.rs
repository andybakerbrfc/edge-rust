//! Game definitions.
//!
//! The same as in `cpp/ddf/game.h`, where the comments are until no C++ code uses
//! them any more.  Made from the debug information of the C++ compiler.

#![allow(non_camel_case_types)]

use std::ffi::c_int;

use crate::play::ddf::{array_c, lumpname_c, sfx_t, strent_c};
use crate::play::layout;

#[repr(C)]
pub struct gamedef_c {
    pub name: strent_c,
    pub anims: array_c,
    pub mappos: array_c,
    pub background: lumpname_c,
    pub splatpic: lumpname_c,
    pub yah: [lumpname_c; 2],
    pub bg_camera: strent_c,
    pub music: c_int,
    pub percent: *mut sfx_t,
    pub done: *mut sfx_t,
    pub endmap: *mut sfx_t,
    pub nextmap: *mut sfx_t,
    pub accel_snd: *mut sfx_t,
    pub frag_snd: *mut sfx_t,
    pub firstmap: lumpname_c,
    pub namegraphic: lumpname_c,
    pub titlepics: array_c,
    pub titlemusic: c_int,
    pub titletics: c_int,
    pub special_music: c_int,
    pub lighting: c_int,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout_ddf.cc.
layout!(gamedef_c: 272 {
    name: 0,
    anims: 8,
    mappos: 48,
    background: 88,
    splatpic: 98,
    yah: 108,
    bg_camera: 128,
    music: 136,
    percent: 144,
    done: 152,
    endmap: 160,
    nextmap: 168,
    accel_snd: 176,
    frag_snd: 184,
    firstmap: 192,
    namegraphic: 202,
    titlepics: 216,
    titlemusic: 256,
    titletics: 260,
    special_music: 264,
    lighting: 268,
});
