//! Angles and vectors of the play simulation and the renderer.
//!
//! A translation of `cpp/src/m_math.cc`, for the C++ code which still uses it.
//! The results are the same in every bit, because both use the C library.

#![allow(non_camel_case_types, non_snake_case)]

use std::f64::consts::PI;

/// A full circle has 2^32 units.
pub type angle_t = u32;

/// `(float) ANG180`
const ANG180: f32 = 2_147_483_648.0;

/// Same layout as in cpp/src/m_math.h.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct vec2_t {
    pub x: f32,
    pub y: f32,
}

fn radians(ang: angle_t) -> f64 {
    f64::from(ang) * PI / f64::from(ANG180)
}

#[unsafe(no_mangle)]
pub extern "C" fn M_Sin(ang: angle_t) -> f32 {
    radians(ang).sin() as f32
}

#[unsafe(no_mangle)]
pub extern "C" fn M_Cos(ang: angle_t) -> f32 {
    radians(ang).cos() as f32
}

#[unsafe(no_mangle)]
pub extern "C" fn M_Tan(ang: angle_t) -> f32 {
    radians(ang).tan() as f32
}

#[unsafe(no_mangle)]
pub extern "C" fn M_ATan(slope: f32) -> angle_t {
    // `atan` of a `float` calculates in `float` in C++, and the rest in `double`
    let angle = f64::from(ANG180 * slope.atan()) / PI;
    // Negative angles wrap.  The conversion to `i64` first is what the C++
    // compiler does.
    angle as i64 as angle_t
}

#[unsafe(no_mangle)]
pub extern "C" fn M_Angle2Matrix(ang: angle_t, x: &mut vec2_t, y: &mut vec2_t) {
    x.x = M_Cos(ang);
    x.y = M_Sin(ang);

    y.x = -x.y;
    y.y = x.x;
}
