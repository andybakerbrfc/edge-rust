//! Unit tests for `src/play/p_action.rs`.
//!
//! The gameplay tests check attacks and how monsters move.

use std::ffi::c_void;
use std::ptr;

use crate::world::{attack, mobj, mobjtype, player};
use edge::play::constants::{ANG90, VISIBLE};
use edge::play::ddf::states::state_t;
use edge::play::ddf::thing::{
    EF_DISLOYALTYPE, EF_LESSVIS, HF_INVULNERABLE, HF_QUADRATIC_COMPAT, HF_SIDEGHOST, HF_SIDEIMMUNE,
    MF_TOUCHY, damage_c,
};
use edge::play::p_action::*;
use edge::play::p_mobj::mobj_t;

/// Runs an action with this parameter, or with none.
fn act<T>(action: unsafe extern "C" fn(*mut mobj_t), mo: &mut mobj_t, parameter: Option<&mut T>) {
    // SAFETY: a state in which every number is 0 and every pointer is null
    let mut state: Box<state_t> = unsafe { Box::new(std::mem::zeroed()) };
    state.action_par = parameter.map_or(ptr::null_mut(), |p| (&raw mut *p).cast::<c_void>());
    mo.state = &*state;
    // SAFETY: the object and its state exist
    unsafe { action(mo) };
    mo.state = ptr::null();
}

/// Angles which are calculated are not exact.
fn is_about(angle: u32, expected: u32) -> bool {
    (angle.wrapping_sub(expected) as i32).abs() < 1000
}

const NONE: Option<&mut f32> = None;

#[test]
fn translucency_has_limits_and_defaults() {
    let mut mo = mobj();

    act(P_ActTransSet, &mut mo, NONE);
    assert_eq!((mo.visibility, mo.vis_target), (1.0, 1.0));
    act(P_ActTransSet, &mut mo, Some(&mut 0.25_f32));
    assert_eq!((mo.visibility, mo.vis_target), (0.25, 0.25));
    act(P_ActTransSet, &mut mo, Some(&mut 7.0_f32));
    assert_eq!(mo.visibility, 1.0);

    act(P_ActTransLess, &mut mo, Some(&mut 0.75_f32));
    assert_eq!((mo.visibility, mo.vis_target), (1.0, 0.25));
    act(P_ActTransLess, &mut mo, Some(&mut 0.75_f32));
    assert_eq!(mo.vis_target, 0.0);
    act(P_ActTransMore, &mut mo, NONE);
    assert_eq!(mo.vis_target, 0.05);
    act(P_ActTransFade, &mut mo, NONE);
    assert_eq!(mo.vis_target, 0.0);
}

#[test]
fn alternating_translucency_turns_at_both_ends() {
    let mut mo = mobj();
    let step = || Some(&mut *Box::leak(Box::new(0.5_f32)));

    let mut values = Vec::new();
    for _ in 0..5 {
        act(P_ActTransAlternate, &mut mo, step());
        values.push((mo.vis_target, mo.extendedflags & EF_LESSVIS != 0));
    }
    assert_eq!(
        values,
        [
            (0.5, false),
            (1.0, true),
            (0.5, true),
            (0.0, false),
            (0.5, false)
        ]
    );
}

#[test]
fn lights_can_use_the_old_formula() {
    let (mut mo, mut info) = (mobj(), mobjtype());
    mo.info = &*info;

    act(P_ActDLightSet, &mut mo, Some(&mut 64_i32));
    assert_eq!((mo.dlight.r, mo.dlight.target), (64.0, 64.0));
    act(P_ActDLightFade, &mut mo, Some(&mut -5_i32));
    assert_eq!((mo.dlight.r, mo.dlight.target), (64.0, 0.0));

    info.hyperflags = HF_QUADRATIC_COMPAT;
    act(P_ActDLightSet, &mut mo, Some(&mut 64_i32));
    assert_eq!(mo.dlight.r, 80.0);
}

#[test]
fn actions_turn_and_push_an_object() {
    let mut mo = mobj();

    act(P_ActFaceDir, &mut mo, Some(&mut { ANG90 }));
    act(P_ActTurnDir, &mut mo, Some(&mut { ANG90 / 2 }));
    assert_eq!(mo.angle, ANG90 / 2 * 3);
    act(P_ActTurnDir, &mut mo, NONE);
    assert_eq!(mo.angle, (ANG90 / 2 * 3).wrapping_add(ANG90 * 2));
    act(P_ActFaceDir, &mut mo, NONE);
    assert_eq!(mo.angle, 0);

    act(P_ActMoveFwd, &mut mo, Some(&mut 5.0_f32));
    act(P_ActMoveRight, &mut mo, Some(&mut 3.0_f32));
    act(P_ActMoveUp, &mut mo, Some(&mut 2.0_f32));
    assert!((mo.mom.x - 5.0).abs() < 0.001, "{}", mo.mom.x);
    assert!((mo.mom.y + 3.0).abs() < 0.001, "{}", mo.mom.y);
    assert_eq!(mo.mom.z, 2.0);
    act(P_ActStopMoving, &mut mo, NONE);
    assert_eq!((mo.mom.x, mo.mom.y, mo.mom.z), (0.0, 0.0, 0.0));

    act(P_ActMlookFace, &mut mo, Some(&mut 1.0_f32));
    assert!(is_about(mo.vertangle, ANG90 / 2), "{}", mo.vertangle);
}

#[test]
fn a_monster_looks_at_its_target() {
    let (mut mo, mut target) = (mobj(), mobj());
    target.visibility = VISIBLE;
    (target.y, target.z) = (100.0, 50.0);
    mo.target = &mut *target;

    act(P_ActFaceTarget, &mut mo, NONE);
    assert!(is_about(mo.angle, ANG90), "{}", mo.angle);
    assert!(mo.vertangle > 0 && mo.vertangle < ANG90 / 2);

    // not more than 45 degrees up or down
    target.z = 1000.0;
    act(P_ActFaceTarget, &mut mo, NONE);
    assert_eq!(mo.vertangle, ANG90 / 2);
    target.z = -1000.0;
    act(P_ActFaceTarget, &mut mo, NONE);
    assert_eq!(mo.vertangle, (ANG90 / 2).wrapping_neg());
}

#[test]
fn friends_and_equals_are_not_hurt() {
    let (mut source, mut target) = (mobj(), mobj());
    let (one, other) = (mobjtype(), mobjtype());
    (source.info, target.info) = (&*one, &*other);
    (source.side, target.side) = (1, 1);
    // SAFETY: a damage in which every number is 0
    let damage: damage_c = unsafe { std::mem::zeroed() };

    // without any damage, a hit which is not refused returns 0 as well
    let hit = |source: &mut mobj_t, target: &mut mobj_t| {
        // SAFETY: the objects exist
        unsafe { P_BulletContact(source, target, 0.0, &damage, 0.0, 0.0, 0.0) }
    };
    target.hyperflags = HF_SIDEGHOST;
    assert_eq!(hit(&mut source, &mut target), -1);
    target.hyperflags = HF_SIDEIMMUNE | HF_INVULNERABLE;
    assert_eq!(hit(&mut source, &mut target), 0);

    // an attack which all its classes pass through
    let mut claws = attack();
    claws.attack_class = 2;
    let mut ghost = mobjtype();
    ghost.ghost = 3;
    target.hyperflags = 0;
    target.extendedflags = EF_DISLOYALTYPE;
    target.info = &*ghost;
    source.currentattack = &*claws;
    assert_eq!(hit(&mut source, &mut target), -1);
}

#[test]
fn only_an_armed_thing_in_reach_can_be_used() {
    let (mut user, mut thing, mut info) = (mobj(), mobj(), mobjtype());
    info.touch_state = 1;
    (user.z, user.height) = (0.0, 56.0);
    (thing.z, thing.height) = (100.0, 20.0);
    thing.info = &*info;

    // SAFETY: the objects exist
    let mut used = |thing: &mut mobj_t| unsafe { P_UseThing(&mut *user, thing, 0.0, 200.0) };
    assert!(!used(&mut thing), "it is not armed");
    thing.flags = MF_TOUCHY;
    assert!(!used(&mut thing), "it is too high");
    thing.z = 88.0;
    assert!(used(&mut thing));
    assert_eq!(thing.flags & MF_TOUCHY, 0);
}

#[test]
fn a_monster_reloads_after_some_shots() {
    let (mut mo, mut info) = (mobj(), mobjtype());
    info.reload_shots = 3;
    mo.info = &*info;

    let mut counts = Vec::new();
    for _ in 0..4 {
        act(P_ActReloadCheck, &mut mo, NONE);
        counts.push(mo.shot_count);
    }
    assert_eq!(counts, [1, 2, 0, 1]);
    act(P_ActReloadReset, &mut mo, NONE);
    assert_eq!(mo.shot_count, 0);
}

#[test]
fn swimmers_enter_only_states_which_exist() {
    // without a player, nothing happens
    act(P_ActCheckActivity, &mut mobj(), NONE);

    let (mut mo, mut p) = (mobj(), player());
    p.mo = &mut *mo;
    mo.player = &mut *p;
    mo.on_ladder = -1;
    act(P_ActCheckActivity, &mut mo, NONE);
    assert!(mo.next_state.is_null());
}
