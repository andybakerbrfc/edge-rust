//! Unit tests for `src/play/rad_act.rs`.

use std::ffi::c_void;
use std::ptr;

use crate::world::{rad_script, rad_trigger, rts_state};
use edge::play::rad_act::{RAD_ActJumpOn, RAD_ActRetrigger, RAD_ActSleep};
use edge::play::rad_defs::s_jump_on_t;

#[test]
fn jump_on_uses_the_result_of_the_menu() {
    let (mut script, mut trig) = (rad_script(), rad_trigger());
    let (mut first, mut second) = (rts_state(), rts_state());
    first.label = c"YES".as_ptr().cast_mut();
    second.label = c"NO".as_ptr().cast_mut();
    first.next = &mut *second;
    script.first_state = &mut *first;
    trig.info = &mut *script;

    let mut jump = s_jump_on_t {
        labels: [ptr::null_mut(); 9],
    };
    jump.labels[0] = first.label;
    jump.labels[1] = second.label;
    let param = (&raw mut jump).cast::<c_void>();

    // 0 is for a cancelled menu, and there are only two labels
    for (result, state, wait_tics) in [
        (0, ptr::null_mut(), 0),
        (3, ptr::null_mut(), 0),
        (2, &raw mut *second, 1),
    ] {
        trig.menu_result = result;
        // SAFETY: everything exists
        unsafe { RAD_ActJumpOn(&mut *trig, param) };
        assert_eq!((trig.state, trig.wait_tics), (state, wait_tics));
    }
}

#[test]
fn a_trigger_can_sleep_or_be_activated_again() {
    let mut trig = rad_trigger();
    trig.activated = true;
    trig.acti_players = 3;
    // SAFETY: the trigger exists
    unsafe {
        RAD_ActSleep(&mut *trig, ptr::null_mut());
        assert!(trig.disabled && trig.activated);
        RAD_ActRetrigger(&mut *trig, ptr::null_mut());
    }
    assert!(!trig.activated);
    assert_eq!(trig.acti_players, 0);
}
