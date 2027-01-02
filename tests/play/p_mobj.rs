//! Unit tests for `src/play/p_mobj.rs`.
//!
//! The gameplay tests check how objects move.

use std::ptr;

use crate::world::mobj;
use edge::play::constants::{ANG90, SNCAT_Monster, SNCAT_Object};
use edge::play::ddf::states::state_t;
use edge::play::ddf::thing::{EF_MONSTER, MF_MISSILE};
use edge::play::p_mobj::{
    MO_MIDZ, P_MobjGetSfxCategory, P_SetMobjDirAndSpeed, P_SetMobjState, P_SetMobjStateDeferred,
    mobj_t,
};

#[test]
fn objects_count_their_references() {
    let (mut mo, mut first, mut second) = (mobj(), mobj(), mobj());

    // SAFETY: the objects exist
    unsafe {
        mobj_t::SetTarget(&mut *mo, &mut *first);
        mobj_t::SetTracer(&mut *mo, &mut *first);
        assert_eq!((first.refcount, second.refcount), (2, 0));

        mobj_t::SetTarget(&mut *mo, &mut *second);
        assert_eq!((first.refcount, second.refcount), (1, 1));

        mobj_t::SetTarget(&mut *mo, ptr::null_mut());
        mobj_t::SetTracer(&mut *mo, ptr::null_mut());
        assert_eq!((first.refcount, second.refcount), (0, 0));
    }
}

#[test]
fn the_source_of_a_missile_is_who_fired_the_first_one() {
    let (mut shooter, mut rocket, mut fragment) = (mobj(), mobj(), mobj());
    rocket.flags = MF_MISSILE;

    // SAFETY: the objects exist
    unsafe {
        // without a source, it is the missile itself
        mobj_t::SetRealSource(&mut *fragment, &mut *rocket);
        assert!(ptr::eq(fragment.source, &*rocket));

        mobj_t::SetSource(&mut *rocket, &mut *shooter);
        mobj_t::SetRealSource(&mut *fragment, &mut *rocket);
        assert!(ptr::eq(fragment.source, &*shooter));
    }
}

#[test]
fn a_removed_object_gets_no_new_state() {
    let mut mo = mobj();

    // SAFETY: the object exists, and an object without a state is a removed one
    unsafe {
        assert!(!P_SetMobjState(&mut *mo, 1));
        assert!(!P_SetMobjStateDeferred(&mut *mo, 1, 0));
    }
}

#[test]
fn a_deferred_state_begins_in_the_next_step() {
    let mut mo = mobj();
    // only compared, never read
    let state = ptr::without_provenance::<state_t>(8);
    (mo.state, mo.next_state, mo.tics) = (state, state, 20);

    // SAFETY: the object exists
    assert!(unsafe { P_SetMobjStateDeferred(&mut *mo, 0, 3) });
    assert!(ptr::eq(mo.state, state));
    assert!(mo.next_state.is_null());
    assert_eq!((mo.tics, mo.tic_skip), (0, 3));
}

#[test]
fn the_speed_is_divided_by_direction_and_slope() {
    let mut mo = mobj();
    // SAFETY: the object exists
    unsafe { P_SetMobjDirAndSpeed(&mut *mo, ANG90, 1.0, 10.0) };

    assert_eq!(mo.angle, ANG90);
    assert!(mo.mom.x.abs() < 0.001);
    assert!((mo.mom.y - 7.0711).abs() < 0.001, "{}", mo.mom.y);
    assert!((mo.mom.z - 7.0711).abs() < 0.001, "{}", mo.mom.z);
}

#[test]
fn sounds_have_the_category_of_their_object() {
    let mut mo = mobj();
    (mo.z, mo.height) = (10.0, 56.0);

    // SAFETY: the object exists
    unsafe {
        assert_eq!(MO_MIDZ(&*mo), 38.0);
        assert_eq!(P_MobjGetSfxCategory(&*mo), SNCAT_Object);
        mo.extendedflags = EF_MONSTER;
        assert_eq!(P_MobjGetSfxCategory(&*mo), SNCAT_Monster);
    }
}
