//! Unit tests for `src/play/p_forces.rs`.
//!
//! Point forces need a loaded level.  The gameplay test `forces` has
//! one.

use crate::world::{mobj, sector, touch};
use edge::play::ddf::thing::HF_PUSHABLE;
use edge::play::p_forces::{P_AddSectorForce, P_DestroyAllForces, P_RunForces};
use edge::play::r_defs::extrafloor_t;

/// `MSF_Push` in cpp/src/dm_data.h.
const PUSH: i32 = 0x0200;

/// The movement of an object of height 56 at `z` after one tic, in a sector
/// from 0 to 128, with a force of (64, -128).
fn movement(is_wind: bool, z: f32, water: Option<f32>, sector_type: i32, flags: i32) -> (f32, f32) {
    let (mut sec, mut mo) = (sector(), mobj());
    sec.c_h = 128.0;
    sec.props.r#type = sector_type;
    (mo.z, mo.height, mo.hyperflags) = (z, 56.0, flags);

    // SAFETY: an unused extrafloor has only null pointers
    let mut liquid: Box<extrafloor_t> = unsafe { Box::new(std::mem::zeroed()) };
    if let Some(height) = water {
        liquid.bottom_h = height;
        sec.bottom_liq = &mut *liquid;
    }
    let _node = touch(&mut sec, &mut mo);

    // SAFETY: the sector exists until the forces are destroyed
    unsafe {
        P_AddSectorForce(&mut *sec, is_wind, 64.0, -128.0);
        P_RunForces();
        P_DestroyAllForces();
        // does nothing any more
        P_RunForces();
    }
    (mo.mom.x, mo.mom.y)
}

const ALL: (f32, f32) = (1.0, -2.0);
const HALF: (f32, f32) = (0.5, -1.0);
const NONE: (f32, f32) = (0.0, 0.0);

#[test]
fn wind_is_weaker_on_the_ground() {
    assert_eq!(movement(true, 0.0, None, PUSH, HF_PUSHABLE), HALF);
    assert_eq!(movement(true, 2.0, None, PUSH, HF_PUSHABLE), HALF);
    assert_eq!(movement(true, 2.5, None, PUSH, HF_PUSHABLE), ALL);
}

#[test]
fn wind_does_not_blow_under_water() {
    assert_eq!(movement(true, 0.0, Some(60.0), PUSH, HF_PUSHABLE), NONE);
    assert_eq!(movement(true, 10.0, Some(60.0), PUSH, HF_PUSHABLE), HALF);
    assert_eq!(movement(true, 63.0, Some(60.0), PUSH, HF_PUSHABLE), ALL);
}

#[test]
fn a_current_only_moves_things_on_the_ground_or_in_water() {
    assert_eq!(movement(false, 0.0, None, PUSH, HF_PUSHABLE), ALL);
    assert_eq!(movement(false, 3.0, None, PUSH, HF_PUSHABLE), NONE);
    assert_eq!(movement(false, 0.0, Some(60.0), PUSH, HF_PUSHABLE), ALL);
    assert_eq!(movement(false, 10.0, Some(60.0), PUSH, HF_PUSHABLE), HALF);
    assert_eq!(movement(false, 63.0, Some(60.0), PUSH, HF_PUSHABLE), NONE);
}

#[test]
fn a_force_needs_its_sector_type_and_a_pushable_thing() {
    assert_eq!(movement(false, 0.0, None, 0, HF_PUSHABLE), NONE);
    assert_eq!(movement(false, 0.0, None, PUSH, 0), NONE);
}
