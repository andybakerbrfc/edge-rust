//! Unit tests for `src/play/p_weapon.rs`.

use std::ptr;

use crate::world::{player, weapondef};
use edge::play::constants::{VISIBLE, WPSEL_NoChange, WPSEL_None};
use edge::play::ddf::thing::{AM_DontCare, AM_NoAmmo};
use edge::play::p_weapon::{
    GRIN_TIME, P_FillWeapon, P_MovePsprites, P_TryFillNewWeapon, P_TrySwitchNewWeapon,
};

#[test]
fn a_new_weapon_takes_its_clip_from_the_ammunition() {
    let (mut p, mut info) = (player(), weapondef());
    info.attack_state = [1, 1];
    info.ammo = [2, 3];
    info.clip_size = [10, 30];
    p.weapons[4].info = &mut *info;
    p.ammo[2].num = 15;
    p.ammo[3].num = 29;

    // SAFETY: the player and the weapon exist
    let used = unsafe { P_TryFillNewWeapon(&mut *p, 4, AM_DontCare, ptr::null_mut()) };
    assert!(used);
    // there is not enough for the second one
    assert_eq!(p.weapons[4].clip_size, [10, 0]);
    assert_eq!([p.ammo[2].num, p.ammo[3].num], [5, 29]);
}

#[test]
fn ammunition_which_is_picked_up_fills_only_its_own_clips() {
    let (mut p, mut info) = (player(), weapondef());
    info.attack_state = [1, 1];
    info.ammo = [2, 3];
    info.clip_size = [10, 10];
    p.weapons[0].info = &mut *info;
    let mut quantity = 10;

    // SAFETY: the player and the weapon exist
    unsafe {
        assert!(!P_TryFillNewWeapon(&mut *p, 0, 1, &mut quantity));
        assert!(P_TryFillNewWeapon(&mut *p, 0, 3, &mut quantity));
    }
    assert_eq!(p.weapons[0].clip_size, [0, 10]);
    assert_eq!(quantity, 0);
}

#[test]
fn a_full_weapon_has_only_the_clips_of_its_attacks() {
    let (mut p, mut info) = (player(), weapondef());
    info.attack_state = [1, 0];
    info.ammo = [AM_NoAmmo, 3];
    info.clip_size = [10, 20];
    p.weapons[1].info = &mut *info;

    // SAFETY: the player and the weapon exist
    unsafe { P_FillWeapon(&mut *p, 1) };
    assert_eq!(p.weapons[1].clip_size, [10, 0]);
}

#[test]
fn a_new_weapon_makes_the_face_grin_during_another_change() {
    let mut p = player();
    p.pending_wp = 3;

    // SAFETY: the player exists
    unsafe { P_TrySwitchNewWeapon(&mut *p, -1, 2) };
    assert_eq!(p.grin_count, 0);
    // SAFETY: the player exists
    unsafe { P_TrySwitchNewWeapon(&mut *p, 5, -1) };
    assert_eq!((p.grin_count, p.pending_wp), (GRIN_TIME, 3));
}

#[test]
fn without_a_weapon_only_the_idle_time_changes() {
    let mut p = player();
    (p.ready_wp, p.pending_wp) = (WPSEL_None, WPSEL_NoChange);
    p.psprites[0].vis_target = VISIBLE;

    // SAFETY: the player exists, and has no sprite with an action
    unsafe { P_MovePsprites(&mut *p) };
    assert_eq!(p.idlewait, 1);
    assert_eq!(p.psprites[0].visibility, 0.0);
}
