//! Play functions, animation, global header
//!
//! The parts of `cpp/src/p_local.h` which several files use and which are not
//! the declaration of something else.

#![allow(non_snake_case)]

use std::ffi::c_int;

use crate::play::ddf::thing::damage_c;
use crate::random::{P_Random, P_RandomNegPos};

pub const DEATHVIEWHEIGHT: f32 = 6.0;

/// Follow a player exlusively for 3 seconds.
pub const BASETHRESHOLD: c_int = 100;

/// The reach of a player who uses something.
pub const USE_Z_RANGE: f32 = 32.0;

/// A macro in C++.
///
/// # Safety
///
/// The definition must exist.
///
/// -ACB- 2004/07/22 Moved here since its playsim related
pub unsafe fn DAMAGE_COMPUTE(dam: *const damage_c) -> f32 {
    // SAFETY: see above
    let (nominal, error, linear_max) = unsafe { ((*dam).nominal, (*dam).error, (*dam).linear_max) };

    let mut var = nominal;

    if error > 0.0 {
        var += error * P_RandomNegPos() as f32 / 255.0;
    } else if linear_max > 0.0 {
        var += (linear_max - var) * P_Random() as f32 / 255.0;
    }

    if var < 0.0 { 0.0 } else { var }
}
