//! The definitions of DDF, as C++ has them.
//!
//! `src/def_export.rs` fills them.  They are constant during a game, except for the
//! caches in them.

#![allow(non_camel_case_types)]

use std::ffi::{c_char, c_int};

pub mod anim;
pub mod attack;
pub mod colormap;
pub mod font;
pub mod game;
pub mod image;
pub mod level;
pub mod line;
pub mod playlist;
pub mod sfx;
pub mod states;
pub mod style;
pub mod thing;
pub mod weapon;

/// `epi::strent_c`: a string with a zero at the end, or null.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct strent_c {
    pub data: *mut c_char,
}

/// A `std::vector`, which only C++ uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_t {
    _private: [usize; 3],
}

/// An `epi::array_c` or a class based on it, which only C++ uses.
#[repr(C)]
pub struct array_c {
    _private: [usize; 5],
}

/// A sound effect, from `cpp/ddf/sfx.h`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sfx_t {
    pub num: c_int,
    /// There are `num` of them.
    pub sounds: [c_int; 1],
}

/// The name of a lump, with a zero at the end.
pub type lumpname_c = [c_char; 10];
