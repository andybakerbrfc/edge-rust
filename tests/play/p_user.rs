//! Unit tests for `src/play/p_user.rs`.

use crate::world::{mobjtype, player, weapondef};
use edge::play::constants::{WPSEL_NoChange, WPSEL_None};
use edge::play::p_user::{
    P_PlayerSwitchWeapon, P_RemoveWeapon, P_UpdateAvailWeapons, P_UpdateTotalArmour,
};

#[test]
fn armour_is_added_up_to_a_limit() {
    let (mut p, green) = (player(), mobjtype());
    p.armours[0] = 50.0;
    p.armours[2] = 30.0;
    p.armour_types[1] = &*green;
    p.armour_types[2] = &*green;

    // SAFETY: the player exists
    unsafe { P_UpdateTotalArmour(&mut *p) };
    assert_eq!(p.totalarmour, 80.0);
    assert!(p.armour_types[1].is_null());
    assert!(!p.armour_types[2].is_null());

    p.armours[4] = 990.0;
    // SAFETY: the player exists
    unsafe { P_UpdateTotalArmour(&mut *p) };
    assert_eq!(p.totalarmour, 999.0);
}

#[test]
fn the_status_bar_shows_the_keys_of_owned_weapons() {
    let (mut p, mut pistol, mut hidden) = (player(), weapondef(), weapondef());
    pistol.bind_key = 2;
    hidden.bind_key = -1;
    p.avail_weapons = [1; 10];
    for (slot, info) in [(0, &mut pistol), (1, &mut hidden)] {
        p.weapons[slot].owned = true;
        p.weapons[slot].info = &mut **info;
    }

    // SAFETY: the player and the weapons exist
    unsafe { P_UpdateAvailWeapons(&mut *p) };
    assert_eq!(p.avail_weapons, [0, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn a_player_can_only_switch_to_another_owned_weapon() {
    let (mut p, mut fist, mut pistol, mut other) =
        (player(), weapondef(), weapondef(), weapondef());
    p.weapons[0].owned = true;
    p.weapons[0].info = &mut *fist;
    p.weapons[3].owned = true;
    p.weapons[3].info = &mut *pistol;
    p.pending_wp = WPSEL_NoChange;

    // SAFETY: the player and the weapons exist
    unsafe {
        assert!(!P_PlayerSwitchWeapon(&mut *p, &mut *other));
        assert!(!P_PlayerSwitchWeapon(&mut *p, &mut *fist));
        assert_eq!(p.pending_wp, WPSEL_NoChange);

        assert!(P_PlayerSwitchWeapon(&mut *p, &mut *pistol));
        assert_eq!(p.pending_wp, 3);
    }
}

#[test]
fn a_removed_weapon_leaves_its_key() {
    let (mut p, mut pistol) = (player(), weapondef());
    pistol.bind_key = 2;
    p.ready_wp = WPSEL_None;
    p.pending_wp = WPSEL_NoChange;
    p.key_choices[2] = 6;
    p.weapons[6].owned = true;
    p.weapons[6].info = &mut *pistol;

    // SAFETY: the player and the weapon exist
    unsafe {
        assert!(P_RemoveWeapon(&mut *p, &mut *pistol));
        assert!(!p.weapons[6].owned);
        assert!(p.weapons[6].info.is_null());
        assert_eq!(p.key_choices[2], WPSEL_None);
        assert!(!P_RemoveWeapon(&mut *p, &mut *pistol));
    }
}
