//! Unit tests for `src/play/p_map.rs`.
//!
//! The gameplay tests check how objects move and shoot.

use std::ptr;

use crate::world::{extrafloor, mobj, mobjtype, sector};
use edge::play::ddf::line::{EXFL_Liquid, EXFL_Thick, extrafloordef_c};
use edge::play::p_map::{MISSILERANGE, P_CheckSolidSectorMove, P_TargetTheory};

#[test]
fn a_shot_without_a_target_goes_far_ahead() {
    let (mut source, mut target, mut info) = (mobj(), mobj(), mobjtype());
    info.shotheight = 0.5;
    (source.x, source.y, source.z, source.height) = (10.0, 20.0, 30.0, 40.0);
    source.info = &*info;
    (target.x, target.y, target.z, target.height) = (1.0, 2.0, 3.0, 8.0);

    let (mut x, mut y, mut z) = (0.0, 0.0, 0.0);
    // SAFETY: the objects exist
    unsafe {
        P_TargetTheory(&mut *source, &mut *target, &mut x, &mut y, &mut z);
        assert_eq!((x, y, z), (1.0, 2.0, 7.0));

        P_TargetTheory(&mut *source, ptr::null_mut(), &mut x, &mut y, &mut z);
        assert_eq!((x, y, z), (10.0 + MISSILERANGE, 20.0, 50.0));

        source.info = ptr::null();
        P_TargetTheory(&mut *source, ptr::null_mut(), &mut x, &mut y, &mut z);
        assert_eq!(z, 58.0);
    }
}

/// Can the floor or ceiling of a dummy sector from 0 to 16 move, if its extrafloor
/// is in a sector from -64 to 128?
fn can_move(r#type: i32, is_ceiling: bool, dh: f32) -> bool {
    let (mut dummy, mut room, mut ef) = (sector(), sector(), extrafloor());
    // SAFETY: a definition in which every number is 0 and every pointer is null
    let mut info: Box<extrafloordef_c> = unsafe { Box::new(std::mem::zeroed()) };
    info.r#type = r#type;
    (dummy.f_h, dummy.c_h) = (0.0, 16.0);
    (room.f_h, room.c_h) = (-64.0, 128.0);
    ef.ef_info = &*info;
    ef.sector = &mut *room;
    ef.bottom_h = 0.0;
    ef.top_h = if r#type & EXFL_Thick != 0 { 16.0 } else { 0.0 };
    dummy.control_floors = &mut *ef;

    // SAFETY: the sectors and the extrafloor exist
    unsafe { P_CheckSolidSectorMove(&mut *dummy, is_ceiling, dh) }
}

#[test]
fn a_thick_extrafloor_stays_in_its_sector() {
    assert!(can_move(EXFL_Thick, true, 112.0));
    assert!(!can_move(EXFL_Thick, true, 113.0));
    assert!(can_move(EXFL_Thick, true, -16.0));
    assert!(!can_move(EXFL_Thick, true, -17.0));

    assert!(can_move(EXFL_Thick, false, -64.0));
    assert!(!can_move(EXFL_Thick, false, -65.0));
    assert!(can_move(EXFL_Thick, false, 16.0));
    assert!(!can_move(EXFL_Thick, false, 17.0));
}

#[test]
fn a_thin_extrafloor_moves_with_the_floor() {
    assert!(can_move(0, false, 16.0));
    assert!(can_move(0, false, -64.0));
    assert!(!can_move(0, false, -65.0));
    // the ceiling of its dummy sector does nothing
    assert!(can_move(0, true, 1000.0));
}

#[test]
fn a_liquid_moves_everywhere() {
    assert!(can_move(EXFL_Liquid, false, -1000.0));
    assert!(can_move(EXFL_Liquid | EXFL_Thick, true, 1000.0));
}

#[test]
fn a_floor_stops_below_an_extrafloor() {
    let (mut room, mut ef) = (sector(), extrafloor());
    (room.f_h, room.c_h) = (0.0, 128.0);
    (ef.bottom_h, ef.top_h) = (48.0, 64.0);
    room.bottom_ef = &mut *ef;
    room.top_ef = &mut *ef;

    // SAFETY: the sector and the extrafloor exist
    unsafe {
        assert!(P_CheckSolidSectorMove(&mut *room, false, 48.0));
        assert!(!P_CheckSolidSectorMove(&mut *room, false, 49.0));
        assert!(P_CheckSolidSectorMove(&mut *room, true, 0.0));
    }
}
