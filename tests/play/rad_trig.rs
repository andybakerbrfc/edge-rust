//! Unit tests for `src/play/rad_trig.rs`.

use std::ptr;

use crate::world::{mobj, rad_script, rad_trigger, rts_state};
use edge::play::ddf::thing::HF_WAIT_UNTIL_DEAD;
use edge::play::rad_trig::{
    RAD_EnableByTag, RAD_FindStateByLabel, RAD_FindTriggerByName, RAD_GroupTriggerTags,
    RAD_MonsterIsDead, RAD_WithinRadius, active_triggers,
};

#[test]
fn a_negative_radius_is_everywhere() {
    let (mut mo, mut script) = (mobj(), rad_script());
    mo.x = 1000.0;
    mo.radius = 20.0;
    mo.height = 56.0;
    script.rad_x = -1.0;
    script.rad_y = -1.0;
    script.rad_z = -1.0;
    // SAFETY: both exist
    let is_within = |mo: &mut _, script: &mut _| unsafe { RAD_WithinRadius(mo, script) };
    assert!(is_within(&mut *mo, &mut *script));

    // the edge of the object counts
    script.rad_x = 980.0;
    assert!(is_within(&mut *mo, &mut *script));
    script.rad_x = 979.0;
    assert!(!is_within(&mut *mo, &mut *script));
    script.rad_x = -1.0;

    // the middle of the object is at 28
    script.z = -10.0;
    script.rad_z = 10.0;
    assert!(is_within(&mut *mo, &mut *script));
    script.rad_z = 9.0;
    assert!(!is_within(&mut *mo, &mut *script));
}

#[test]
fn labels_ignore_case_and_underscores() {
    let (mut script, mut first, mut second) = (rad_script(), rts_state(), rts_state());
    second.label = c"MY_LABEL".as_ptr().cast_mut();
    first.next = &mut *second;
    script.first_state = &mut *first;
    // SAFETY: everything exists
    unsafe {
        let found = RAD_FindStateByLabel(&mut *script, c"mylabel".as_ptr());
        assert!(ptr::eq(found, &*second));
        assert!(RAD_FindStateByLabel(&mut *script, c"other".as_ptr()).is_null());
    }
}

/// This is one test, because all triggers are in one list.
#[test]
fn triggers_are_found_by_their_tag_name_and_monsters() {
    let (mut with_tag, mut without) = (rad_script(), rad_script());
    with_tag.tag = 5;
    without.script_name = c"Other".as_ptr().cast_mut();
    let mut triggers = [rad_trigger(), rad_trigger(), rad_trigger()];
    triggers[0].info = &mut *with_tag;
    triggers[1].info = &mut *without;
    triggers[2].info = &mut *with_tag;
    let states = |list: &[Box<_>; 3]| {
        list.each_ref()
            .map(|trig: &Box<edge::play::rad_defs::rad_trigger_t>| trig.disabled)
    };

    // SAFETY: everything exists until the list is empty again
    unsafe {
        for trig in &mut triggers {
            RAD_GroupTriggerTags(&mut **trig);
            trig.next = active_triggers;
            active_triggers = &mut **trig;
        }

        RAD_EnableByTag(ptr::null_mut(), 5, true);
        assert_eq!(states(&triggers), [true, false, true]);
        RAD_EnableByTag(ptr::null_mut(), 5, false);
        assert_eq!(states(&triggers), [false, false, false]);
        RAD_EnableByTag(ptr::null_mut(), 6, true);
        assert_eq!(states(&triggers), [false, false, false]);

        let found = RAD_FindTriggerByName(c"OTHER".as_ptr());
        assert!(ptr::eq(found, &*triggers[1]));

        triggers[1].wud_tag = 70000;
        triggers[1].wud_count = 2;
        let mut mo = mobj();
        mo.tag = 70000;
        mo.hyperflags = HF_WAIT_UNTIL_DEAD;
        // it only dies once
        RAD_MonsterIsDead(&mut *mo);
        RAD_MonsterIsDead(&mut *mo);
        assert_eq!(triggers[1].wud_count, 1);

        active_triggers = ptr::null_mut();
    }
}
