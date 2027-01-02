//! EDGE Weapon (player sprites) Action Code
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_weapon.cc`.
//!
//! -KM- 1998/11/25 Added/Changed stuff for weapons.ddf

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::ffi::{CStr, c_int, c_void};
use std::ptr;

use crate::bridge::I_Error;
use crate::m_math::{M_Cos, M_Sin, angle_t};
use crate::play::SYS_ASSERT;
use crate::play::constants::{
    ANG180, BT_ATTACK, EBT_RELOAD, EBT_SECONDATK, INVISIBLE, PST_DEAD, S_NULL, SNCAT_Opponent,
    SNCAT_Weapon, TICRATE, VISIBLE, WPSEL_NoChange, WPSEL_None,
};
use crate::play::cpp::{
    M_WarnError, S_StartFX, S_StopFX, bridge_weapon_sprites_exist,
    bridge_weapon_state, bridge_zoom_fov, consoleplayer, level_flags, players, states,
};
use crate::play::ddf::attack::{AF_SilentToMon, ATK_CLOSECOMBAT};
use crate::play::ddf::sfx_t;
use crate::play::ddf::states::{SFF_Model, state_t};
use crate::play::ddf::thing::{AM_DontCare, AM_NoAmmo, MF_JUSTATTACKED, PW_Jetpack};
use crate::play::ddf::weapon::{
    WPSP_Animated, WPSP_Fresh, WPSP_Manual, WPSP_Partial, WPSP_SilentToMon, WPSP_SwitchAway,
    WPSP_Trigger, weapondef_c,
};
use crate::play::e_player::{MAXWEAPONS, NUMPSPRITES, player_t, pspdef_t};
use crate::play::p_action::P_PlayerAttack;
use crate::play::p_enemy::P_NoiseAlert;
use crate::play::p_map::P_MapTargetAutoAim;
use crate::play::p_mobj::{P_SetMobjStateDeferred, mobj_t};
use crate::play::p_tick::leveltime;
use crate::play::rad_trig::RAD_EnableByTag;
use crate::random::{M_RandomTest, P_RandomTest};

// `psprnum_t` in cpp/src/p_weapon.h
const ps_weapon: usize = 0;
const ps_flash: usize = 1;
const ps_crosshair: usize = 2;

/// weapon is being removed (or upgraded)
pub const PLWEP_Removing: c_int = 0x0001;

// From cpp/src/p_local.h

pub const GRIN_TIME: c_int = TICRATE * 2;

const LOWERSPEED: f32 = 6.0;
const RAISESPEED: f32 = 6.0;

const WEAPONBOTTOM: f32 = 128.0;
const WEAPONTOP: f32 = 32.0;

const MAX_PSP_LOOP: c_int = 10;

// All unsafe functions below have the same condition.  The public ones repeat it.
//
// # Safety
//
// The level must be loaded.  The player must exist and have an object, and the
// object of an action must have a player.

unsafe fn WeapSfxCat(p: *const player_t) -> c_int {
    // SAFETY: see above
    unsafe {
        if ptr::eq(p, players[consoleplayer as usize]) {
            SNCAT_Weapon
        } else {
            SNCAT_Opponent
        }
    }
}

/// Plays a sound of a weapon at the object of the player.
unsafe fn start_sound(p: *mut player_t, sound: *mut sfx_t) {
    // SAFETY: see above
    unsafe { S_StartFX(sound, WeapSfxCat(p), (*p).mo.cast(), 0) }
}

/// The definition of the weapon which the player holds.
unsafe fn ready_info(p: *const player_t) -> *mut weapondef_c {
    // SAFETY: see above
    unsafe { (*p).weapons[(*p).ready_wp as usize].info }
}

/// The state with this number, or null for `S_NULL`.
unsafe fn state_or_null(stnum: c_int) -> *const state_t {
    // SAFETY: see above
    if stnum == S_NULL {
        ptr::null()
    } else {
        unsafe { states.add(stnum as usize) }
    }
}

/// The sprite of the player which does an action, and its parameter.  The parameter
/// is null if there is none.
unsafe fn action_sprite(p: *mut player_t) -> (*mut pspdef_t, *mut c_void) {
    // SAFETY: see above
    unsafe {
        let psp = &raw mut (*p).psprites[(*p).action_psp as usize];
        let state = (*psp).state;
        (
            psp,
            if state.is_null() {
                ptr::null_mut()
            } else {
                (*state).action_par
            },
        )
    }
}

unsafe fn P_SetPsprite(p: *mut player_t, position: usize, stnum: c_int, info: *mut weapondef_c) {
    let mut stnum = stnum;

    // SAFETY: see above
    unsafe {
        let psp = &raw mut (*p).psprites[position];

        if stnum == S_NULL {
            // object removed itself
            (*psp).state = ptr::null();
            (*psp).next_state = ptr::null();
            return;
        }

        // state is old? -- Mundo hack for DDF inheritance
        if !info.is_null() {
            stnum = bridge_weapon_state(info, stnum);
        }

        let st = states.add(stnum as usize);

        // model interpolation stuff
        let old = (*psp).state;
        let is_model = |state: *const state_t| c_int::from((*state).flags) & SFF_Model != 0;

        (*p).weapon_last_frame = if !old.is_null()
            && is_model(st)
            && is_model(old)
            && (*st).sprite == (*old).sprite
            && (*st).tics > 1
        {
            c_int::from((*old).frame)
        } else {
            -1
        };

        (*psp).state = st;
        (*psp).tics = (*st).tics;
        (*psp).next_state = state_or_null((*st).nextstate);

        // call action routine

        (*p).action_psp = position as c_int;

        if let Some(action) = (*st).action {
            action((*p).mo);
        }
    }
}

/// -AJA- 2004/11/05: This is preferred method, doesn't run any actions,
///       which (ideally) should only happen during P_MovePsprites().
unsafe fn P_SetPspriteDeferred(p: *mut player_t, position: usize, stnum: c_int) {
    // SAFETY: see above
    unsafe {
        let psp = &raw mut (*p).psprites[position];

        if stnum == S_NULL || (*psp).state.is_null() {
            P_SetPsprite(p, position, stnum, ptr::null_mut());
            return;
        }

        (*psp).tics = 0;
        (*psp).next_state = states.add(stnum as usize);
    }
}

/// returns true if the sprite(s) for the weapon exist.  Prevents being
/// able to e.g. select the super shotgun when playing with a DOOM 1
/// IWAD (and cheating).
///
/// -KM- 1998/12/16 Added check to make sure sprites exist.
/// -AJA- 2000: Made into a separate routine.
///
/// # Safety
///
/// The definition must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_CheckWeaponSprite(info: *mut weapondef_c) -> bool {
    // SAFETY: see above
    unsafe { (*info).up_state != S_NULL && bridge_weapon_sprites_exist(info) }
}

unsafe fn ButtonDown(p: *const player_t, ATK: usize) -> bool {
    // SAFETY: see above
    unsafe {
        if ATK == 0 {
            (*p).cmd.buttons & BT_ATTACK != 0
        } else {
            (*p).cmd.extbuttons & EBT_SECONDATK != 0
        }
    }
}

unsafe fn WeaponCanFire(p: *const player_t, idx: c_int, ATK: usize) -> bool {
    // SAFETY: see above
    unsafe {
        let weapon = &raw const (*p).weapons[idx as usize];
        let info = (*weapon).info;

        let ATK = if (*info).shared_clip { 0 } else { ATK };

        // the order here is important, to allow NoAmmo+Clip weapons.
        if (*info).clip_size[ATK] > 0 {
            return (*info).ammopershot[ATK] <= (*weapon).clip_size[ATK];
        }

        if (*info).ammo[ATK] == AM_NoAmmo {
            return true;
        }

        (*info).ammopershot[ATK] <= (*p).ammo[(*info).ammo[ATK] as usize].num
    }
}

/// C++ also had an older function `WeaponCanPartialReload`, which was turned off.
unsafe fn WeaponCanReload(p: *const player_t, idx: c_int, ATK: usize, allow_top_up: bool) -> bool {
    // SAFETY: see above
    unsafe {
        let weapon = &raw const (*p).weapons[idx as usize];
        let info = (*weapon).info;

        let can_fire = WeaponCanFire(p, idx, ATK);

        let ATK = if (*info).shared_clip { 0 } else { ATK };

        let is_partial = (*info).specials[ATK] & WPSP_Partial != 0;
        let allow_top_up = allow_top_up && is_partial;

        // for non-clip weapon, can reload whenever enough ammo is avail.
        if (*info).clip_size[ATK] == 0 {
            return can_fire;
        }

        // clip check (cannot reload if clip is full)
        if (*weapon).clip_size[ATK] == (*info).clip_size[ATK] {
            return false;
        }

        // for clip weapons, cannot reload until clip is empty.
        if can_fire && !allow_top_up {
            return false;
        }

        // for NoAmmo+Clip weapons, can always refill it
        if (*info).ammo[ATK] == AM_NoAmmo {
            return true;
        }

        // ammo check...
        let total = (*p).ammo[(*info).ammo[ATK] as usize].num;

        if is_partial {
            return (*info).ammopershot[ATK] <= total;
        }

        (*info).clip_size[ATK] - (*weapon).clip_size[ATK] <= total
    }
}

/// Returns true when weapon will either fire or reload
/// (assuming the button is held down).
unsafe fn WeaponCouldAutoFire(p: *const player_t, idx: c_int, ATK: usize) -> bool {
    // SAFETY: see above
    unsafe {
        let weapon = &raw const (*p).weapons[idx as usize];
        let info = (*weapon).info;

        if (*info).attack_state[ATK] == S_NULL {
            return false;
        }

        let ATK = if (*info).shared_clip { 0 } else { ATK };

        if (*info).ammo[ATK] == AM_NoAmmo {
            return true;
        }

        let total = (*p).ammo[(*info).ammo[ATK] as usize].num;

        if (*info).clip_size[ATK] == 0 {
            return (*info).ammopershot[ATK] <= total;
        }

        // for clip weapons, either need a non-empty clip or enough
        // ammo to fill the clip (which is able to be filled without the
        // manual reload key).
        (*info).ammopershot[ATK] <= (*weapon).clip_size[ATK]
            || ((*info).clip_size[ATK] <= total
                && (*info).specials[ATK] & (WPSP_Trigger | WPSP_Fresh) != 0)
    }
}

unsafe fn GotoDownState(p: *mut player_t) {
    // SAFETY: see above
    unsafe {
        let newstate = (*ready_info(p)).down_state;

        P_SetPspriteDeferred(p, ps_weapon, newstate);
        P_SetPsprite(p, ps_crosshair, S_NULL, ptr::null_mut());
    }
}

unsafe fn GotoReadyState(p: *mut player_t) {
    // SAFETY: see above
    unsafe {
        let info = ready_info(p);

        P_SetPspriteDeferred(p, ps_weapon, (*info).ready_state);
        P_SetPspriteDeferred(p, ps_crosshair, (*info).crosshair);
    }
}

unsafe fn GotoEmptyState(p: *mut player_t) {
    // SAFETY: see above
    unsafe {
        let newstate = (*ready_info(p)).empty_state;

        P_SetPspriteDeferred(p, ps_weapon, newstate);
        P_SetPsprite(p, ps_crosshair, S_NULL, ptr::null_mut());
    }
}

unsafe fn GotoAttackState(p: *mut player_t, ATK: usize, can_warmup: bool) {
    // SAFETY: see above
    unsafe {
        let info = ready_info(p);

        let mut newstate = (*info).attack_state[ATK];

        if (*p).remember_atk[ATK] >= 0 {
            newstate = (*p).remember_atk[ATK];
            (*p).remember_atk[ATK] = -1;
        } else if can_warmup && (*info).warmup_state[ATK] != S_NULL {
            newstate = (*info).warmup_state[ATK];
        }

        if newstate != S_NULL {
            P_SetPspriteDeferred(p, ps_weapon, newstate);
            (*p).idlewait = 0;
        }
    }
}

unsafe fn ReloadWeapon(p: *mut player_t, idx: c_int, ATK: usize) {
    // SAFETY: see above
    unsafe {
        let weapon = &raw mut (*p).weapons[idx as usize];
        let info = (*weapon).info;

        if (*info).clip_size[ATK] == 0 {
            return;
        }

        // for NoAmmo+Clip weapons, can always refill it
        if (*info).ammo[ATK] == AM_NoAmmo {
            (*weapon).clip_size[ATK] = (*info).clip_size[ATK];
            return;
        }

        let stock = &raw mut (*p).ammo[(*info).ammo[ATK] as usize].num;
        let qty = ((*info).clip_size[ATK] - (*weapon).clip_size[ATK]).min(*stock);

        SYS_ASSERT!(qty > 0);

        (*weapon).clip_size[ATK] += qty;
        *stock -= qty;
    }
}

unsafe fn GotoReloadState(p: *mut player_t, ATK: usize) {
    // SAFETY: see above
    unsafe {
        let info = ready_info(p);

        let mut ATK = if (*info).shared_clip { 0 } else { ATK };

        ReloadWeapon(p, (*p).ready_wp, ATK);

        // second attack will fall-back to using normal reload states.
        if ATK == 1 && (*info).reload_state[ATK] == S_NULL {
            ATK = 0;
        }

        if (*info).reload_state[ATK] != S_NULL {
            P_SetPspriteDeferred(p, ps_weapon, (*info).reload_state[ATK]);
            (*p).idlewait = 0;
        }

        // if player has reload states, use 'em baby
        let mo = (*p).mo;
        if (*(*mo).info).reload_state != S_NULL {
            P_SetMobjStateDeferred(mo, (*(*mo).info).reload_state, 0);
        }
    }
}

/// Not enough ammo to shoot, selects the next weapon to use.
/// In some cases we prefer to reload the weapon (if we can).
/// The NO_SWITCH special prevents the switch, enter empty or ready
/// states instead.
unsafe fn SwitchAway(p: *mut player_t, ATK: usize, reload: bool) {
    // SAFETY: see above
    unsafe {
        let info = ready_info(p);

        if reload && WeaponCanReload(p, (*p).ready_wp, ATK, false) {
            GotoReloadState(p, ATK);
        } else if (*info).specials[ATK] & WPSP_SwitchAway != 0 {
            P_SelectNewWeapon(p, -100, AM_DontCare);
        } else if (*info).empty_state != S_NULL && !WeaponCouldAutoFire(p, (*p).ready_wp, 0) {
            GotoEmptyState(p);
        } else {
            GotoReadyState(p);
        }
    }
}

/// The field of view if the player keeps the zoom without one of the weapon.
unsafe fn general_zoom_fov() -> c_int {
    // SAFETY: see above
    unsafe {
        if level_flags.limit_zoom {
            0
        } else {
            bridge_zoom_fov()
        }
    }
}

/// Starts bringing the pending weapon up
/// from the bottom of the screen.
unsafe fn P_BringUpWeapon(p: *mut player_t) {
    // SAFETY: see above
    unsafe {
        let sel = (*p).pending_wp;

        SYS_ASSERT!(sel != WPSEL_NoChange);

        (*p).ready_wp = sel;

        (*p).pending_wp = WPSEL_NoChange;
        (*p).psprites[ps_weapon].sy = WEAPONBOTTOM - WEAPONTOP;

        (*p).remember_atk = [-1, -1];
        (*p).idlewait = 0;
        (*p).weapon_last_frame = -1;

        if sel == WPSEL_None {
            (*p).attackdown = [false, false];

            P_SetPsprite(p, ps_weapon, S_NULL, ptr::null_mut());
            P_SetPsprite(p, ps_flash, S_NULL, ptr::null_mut());
            P_SetPsprite(p, ps_crosshair, S_NULL, ptr::null_mut());

            (*p).zoom_fov = 0;
            return;
        }

        let info = ready_info(p);

        // update current key choice
        if (*info).bind_key >= 0 {
            (*p).key_choices[(*info).bind_key as usize] = sel;
        }

        if (*info).specials[0] & WPSP_Animated != 0 {
            (*p).psprites[ps_weapon].sy = 0.0;
        }

        if (*p).zoom_fov > 0 {
            (*p).zoom_fov = if (*info).zoom_fov > 0 {
                (*info).zoom_fov as c_int
            } else {
                general_zoom_fov()
            };
        }

        if !(*info).start.is_null() {
            start_sound(p, (*info).start);
        }

        P_SetPspriteDeferred(p, ps_weapon, (*info).up_state);
        P_SetPsprite(p, ps_flash, S_NULL, ptr::null_mut());
        P_SetPsprite(p, ps_crosshair, S_NULL, ptr::null_mut());

        (*p).refire = if (*info).refire_inacc { 0 } else { 1 };
    }
}

/// next/prev order value, from `cpp/ddf/weapon.h`
unsafe fn KeyPri(info: *const weapondef_c, idx: c_int) -> c_int {
    // SAFETY: see above
    unsafe {
        let key = 1 + (*info).bind_key.min(10).max(-1);
        let pri = 1 + (*info).priority.min(900).max(-1);

        (pri * 20 + key) * 100 + idx
    }
}

/// C++ also had an older version of this, which was turned off.
///
/// # Safety
///
/// The player must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_DesireWeaponChange(p: *mut player_t, key: c_int) {
    // SAFETY: see above
    unsafe {
        // optimisation: don't keep calculating this over and over
        // while the user holds down the same number key.
        if (*p).pending_wp >= 0 {
            let info = (*p).weapons[(*p).pending_wp as usize].info;

            SYS_ASSERT!(!info.is_null());

            if (*info).bind_key == key {
                return;
            }
        }

        let ready = if (*p).ready_wp >= 0 {
            ready_info(p)
        } else {
            ptr::null_mut()
        };

        let base_pri = if !ready.is_null() {
            KeyPri(ready, (*p).ready_wp)
        } else {
            0
        };

        let mut close_idx = -1;
        let mut close_pri = 99999999;
        let mut wrap_idx = -1;
        let mut wrap_pri = close_pri;

        for i in 0..MAXWEAPONS as c_int {
            if i == (*p).ready_wp {
                continue;
            }

            let weapon = &raw const (*p).weapons[i as usize];

            if !(*weapon).owned {
                continue;
            }

            let info = (*weapon).info;

            if (*info).bind_key != key {
                continue;
            }

            if !P_CheckWeaponSprite(info) {
                continue;
            }

            // when key & priority are the same, use the index value
            // to break the deadlock.
            let new_pri = KeyPri(info, i);

            // if the key is different, choose last weapon used on that key
            if !ready.is_null() && (*ready).bind_key != key {
                if (*p).key_choices[key as usize] >= 0 {
                    (*p).pending_wp = (*p).key_choices[key as usize];
                    return;
                }

                // if no last weapon, choose HIGHEST priority
                if close_idx < 0 || new_pri > close_pri {
                    close_idx = i;
                    close_pri = new_pri;
                }
            } else {
                // on same key, use sequence logic
                if new_pri > base_pri && new_pri < close_pri {
                    close_idx = i;
                    close_pri = new_pri;
                }

                if new_pri < wrap_pri {
                    wrap_idx = i;
                    wrap_pri = new_pri;
                }
            }
        }

        if close_idx >= 0 {
            (*p).pending_wp = close_idx;
        } else if wrap_idx >= 0 {
            (*p).pending_wp = wrap_idx;
        }
    }
}

/// Select the next (or previous) weapon which can be fired.
/// The 'dir' parameter is +1 for next (i.e. higher key number)
/// and -1 for previous (lower key number).  When no such
/// weapon exists, nothing happens.
///
/// -AJA- 2005/02/17: added this.
///
/// # Safety
///
/// The player must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_NextPrevWeapon(p: *mut player_t, dir: c_int) {
    // SAFETY: see above
    unsafe {
        if (*p).pending_wp != WPSEL_NoChange {
            return;
        }

        let base_pri = if (*p).ready_wp >= 0 {
            KeyPri(ready_info(p), (*p).ready_wp)
        } else {
            0
        };

        let mut close_idx = -1;
        let mut close_pri = dir * 99999999;
        let mut wrap_idx = -1;
        let mut wrap_pri = close_pri;

        for i in 0..MAXWEAPONS as c_int {
            if i == (*p).ready_wp {
                continue;
            }

            let weapon = &raw const (*p).weapons[i as usize];

            if !(*weapon).owned {
                continue;
            }

            let info = (*weapon).info;

            if (*info).bind_key < 0 {
                continue;
            }

            if !WeaponCouldAutoFire(p, i, 0) {
                continue;
            }

            if !P_CheckWeaponSprite(info) {
                continue;
            }

            // when key & priority are the same, use the index value
            // to break the deadlock.
            let new_pri = KeyPri(info, i);

            // Is the first priority before the second one in this direction?
            let before = |a: c_int, b: c_int| if dir > 0 { a < b } else { a > b };

            if before(base_pri, new_pri) && before(new_pri, close_pri) {
                close_idx = i;
                close_pri = new_pri;
            }

            if before(new_pri, wrap_pri) {
                wrap_idx = i;
                wrap_pri = new_pri;
            }
        }

        if close_idx >= 0 {
            (*p).pending_wp = close_idx;
        } else if wrap_idx >= 0 {
            (*p).pending_wp = wrap_idx;
        }
    }
}

/// Out of ammo, pick a weapon to change to.
/// Preferences are set here.
///
/// The `ammo' parameter is normally AM_DontCare, meaning that the user
/// ran out of ammo while firing.  Otherwise it is some ammo just
/// picked up by the player.
///
/// This routine deliberately ignores second attacks.
///
/// # Safety
///
/// The player must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SelectNewWeapon(p: *mut player_t, priority: c_int, ammo: c_int) {
    let mut priority = priority;

    // SAFETY: see above
    unsafe {
        for i in 0..MAXWEAPONS as c_int {
            let weapon = &raw const (*p).weapons[i as usize];
            let info = (*weapon).info;

            if !(*weapon).owned {
                continue;
            }

            if (*info).dangerous || (*info).priority < priority {
                continue;
            }

            if ammo != AM_DontCare && (*info).ammo[0] != ammo {
                continue;
            }

            if !WeaponCouldAutoFire(p, i, 0) {
                continue;
            }

            if !P_CheckWeaponSprite(info) {
                continue;
            }

            (*p).pending_wp = i;
            priority = (*info).priority;
        }

        // all out of choices ?
        if priority < 0 {
            (*p).pending_wp = if ammo == AM_DontCare {
                WPSEL_None
            } else {
                WPSEL_NoChange
            };
            return;
        }

        if (*p).pending_wp == (*p).ready_wp {
            (*p).pending_wp = WPSEL_NoChange;
        }
    }
}

/// # Safety
///
/// The player must exist.
pub unsafe fn P_TrySwitchNewWeapon(p: *mut player_t, new_weap: c_int, new_ammo: c_int) {
    // SAFETY: see above
    unsafe {
        // be cheeky... :-)
        if new_weap >= 0 {
            (*p).grin_count = GRIN_TIME;
        }

        if (*p).pending_wp != WPSEL_NoChange {
            return;
        }

        if !level_flags.weapon_switch
            && (*p).ready_wp != WPSEL_None
            && (WeaponCouldAutoFire(p, (*p).ready_wp, 0)
                || WeaponCouldAutoFire(p, (*p).ready_wp, 1))
        {
            return;
        }

        if new_weap >= 0 {
            if WeaponCouldAutoFire(p, new_weap, 0) {
                (*p).pending_wp = new_weap;
            }
            return;
        }

        SYS_ASSERT!(new_ammo >= 0);

        // We were down to zero ammo, so select a new weapon.
        // Choose the next highest priority weapon than the current one.
        // Don't override any weapon change already underway.
        // Don't change weapon if NO_SWITCH is true.

        let mut priority = -100;

        if (*p).ready_wp >= 0 {
            let w = ready_info(p);

            if (*w).specials[0] & WPSP_SwitchAway == 0 {
                return;
            }

            priority = (*w).priority;
        }

        P_SelectNewWeapon(p, priority, new_ammo);
    }
}

/// When ammo is AM_DontCare, uses any ammo the player has (qty parameter
/// ignored).  Returns true if uses any of the ammo.
///
/// # Safety
///
/// The player must exist and have this weapon.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_TryFillNewWeapon(
    p: *mut player_t,
    idx: c_int,
    ammo: c_int,
    qty: *mut c_int,
) -> bool {
    let mut qty = qty;
    let mut result = false;

    // SAFETY: see above
    unsafe {
        let weapon = &raw mut (*p).weapons[idx as usize];
        let info = (*weapon).info;

        for ATK in 0..2 {
            if (*info).attack_state[ATK] == S_NULL {
                continue;
            }

            // note: NoAmmo+Clip weapons are handled in P_AddWeapon
            if (*info).ammo[ATK] == AM_NoAmmo || (*info).clip_size[ATK] == 0 {
                continue;
            }

            if ammo != AM_DontCare && (*info).ammo[ATK] != ammo {
                continue;
            }

            if ammo == AM_DontCare {
                qty = &raw mut (*p).ammo[(*info).ammo[ATK] as usize].num;
            }

            SYS_ASSERT!(!qty.is_null());

            if (*info).clip_size[ATK] <= *qty {
                (*weapon).clip_size[ATK] = (*info).clip_size[ATK];
                *qty -= (*info).clip_size[ATK];

                result = true;
            }
        }
    }

    result
}

/// # Safety
///
/// The player must exist and have this weapon.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_FillWeapon(p: *mut player_t, slot: c_int) {
    // SAFETY: see above
    unsafe {
        let weapon = &raw mut (*p).weapons[slot as usize];
        let info = (*weapon).info;

        for ATK in 0..2 {
            if (*info).attack_state[ATK] == S_NULL {
                continue;
            }

            if (*info).ammo[ATK] == AM_NoAmmo {
                if (*info).clip_size[ATK] > 0 {
                    (*weapon).clip_size[ATK] = (*info).clip_size[ATK];
                }

                continue;
            }

            (*weapon).clip_size[ATK] = (*info).clip_size[ATK];
        }
    }
}

/// Player died, so put the weapon away.
///
/// # Safety
///
/// The player must exist and have an object.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_DropWeapon(p: *mut player_t) {
    // SAFETY: see above
    unsafe {
        (*p).remember_atk = [-1, -1];

        if (*p).ready_wp != WPSEL_None {
            GotoDownState(p);
        }
    }
}

/// --- Called at start of level for each player ---
///
/// # Safety
///
/// The player must exist and have an object.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SetupPsprites(p: *mut player_t) {
    // SAFETY: see above
    unsafe {
        // remove all psprites
        for i in 0..NUMPSPRITES {
            let psp = &raw mut (*p).psprites[i];

            (*psp).state = ptr::null();
            (*psp).next_state = ptr::null();
            (*psp).sx = 0.0;
            (*psp).sy = 0.0;
            (*psp).visibility = VISIBLE;
            (*psp).vis_target = VISIBLE;
        }

        // choose highest priority FREE weapon as the default
        if (*p).ready_wp == WPSEL_None {
            P_SelectNewWeapon(p, -100, AM_DontCare);
        } else {
            (*p).pending_wp = (*p).ready_wp;
        }

        P_BringUpWeapon(p);
    }
}

/// --- Called every tic by player thinking routine ---
///
/// # Safety
///
/// The player must exist and have an object.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_MovePsprites(p: *mut player_t) {
    // SAFETY: see above
    unsafe {
        // check if player has NO weapon but wants to change
        if (*p).ready_wp == WPSEL_None && (*p).pending_wp != WPSEL_NoChange {
            P_BringUpWeapon(p);
        }

        for i in 0..NUMPSPRITES {
            let psp = &raw mut (*p).psprites[i];

            // a null state means not active
            if (*psp).state.is_null() {
                continue;
            }

            for _loop_count in 0..MAX_PSP_LOOP {
                // drop tic count and possibly change state
                // Note: a -1 tic count never changes.
                if (*psp).tics < 0 {
                    break;
                }

                (*psp).tics -= 1;

                if (*psp).tics > 0 {
                    break;
                }

                let info = if (*p).ready_wp >= 0 {
                    ready_info(p)
                } else {
                    ptr::null_mut()
                };

                let next = (*psp).next_state;
                let stnum = if next.is_null() {
                    S_NULL
                } else {
                    next.offset_from(states) as c_int
                };
                P_SetPsprite(p, i, stnum, info);

                if (*psp).tics != 0 {
                    break;
                }
            }

            // handle translucency fades
            (*psp).visibility = (34.0 * (*psp).visibility + (*psp).vis_target) / 35.0;
        }

        (*p).psprites[ps_flash].sx = (*p).psprites[ps_weapon].sx;
        (*p).psprites[ps_flash].sy = (*p).psprites[ps_weapon].sy;

        (*p).idlewait += 1;
    }
}

//----------------------------------------------------------------------------
//  ACTION HANDLERS
//----------------------------------------------------------------------------

/// C++ also had code to prevent noticeable jumps, which was turned off because it
/// did not really work with low framerates.
unsafe fn BobWeapon(p: *mut player_t, info: *const weapondef_c) {
    // SAFETY: see above
    unsafe {
        let hasjetpack = (*p).powers[PW_Jetpack as usize] > 0.0;
        let (psp, _) = action_sprite(p);

        let mut new_sx = 0.0;
        let mut new_sy = 0.0;

        // bob the weapon based on movement speed
        if !hasjetpack {
            let mut angle = (128 * leveltime as angle_t) << 19;
            new_sx = (*p).bob * (*info).swaying * M_Cos(angle);

            angle &= ANG180 - 1;
            new_sy = (*p).bob * (*info).bobbing * M_Sin(angle);
        }

        (*psp).sx = new_sx;
        (*psp).sy = new_sy;
    }
}

/// The player can fire the weapon
/// or change to another weapon at this time.
/// Follows after getting weapon up,
/// or after previous attack/fire sequence.
///
/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_WeaponReady(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (psp, _) = action_sprite(p);

        SYS_ASSERT!((*p).ready_wp != WPSEL_None);

        let ready_wp = (*p).ready_wp;
        let info = ready_info(p);

        // check for change if player is dead, put the weapon away
        if (*p).pending_wp != WPSEL_NoChange || (*p).health <= 0.0 {
            // change weapon (pending weapon should already be validated)
            GotoDownState(p);
            return;
        }

        let in_state = |stnum: c_int| ptr::eq((*psp).state, states.add(stnum as usize));

        // check for emptiness.  The ready_state check is needed since this
        // code is also used by the EMPTY action (prevent looping).
        if (*info).empty_state != S_NULL
            && !WeaponCouldAutoFire(p, ready_wp, 0)
            && in_state((*info).ready_state)
        {
            // don't use Deferred here, since we don't want the weapon to
            // display the ready sprite (even only briefly).
            P_SetPsprite(p, ps_weapon, (*info).empty_state, info);
            return;
        }

        if !(*info).idle.is_null()
            && (in_state((*info).ready_state)
                || ((*info).empty_state != S_NULL && in_state((*info).empty_state)))
        {
            start_sound(p, (*info).idle);
        }

        let fire_0 = ButtonDown(p, 0);
        let fire_1 = ButtonDown(p, 1);

        if fire_0 != fire_1 {
            for ATK in 0..2 {
                if !ButtonDown(p, ATK) {
                    continue;
                }

                if (*info).attack_state[ATK] == S_NULL {
                    continue;
                }

                // check for fire: the missile launcher and bfg do not auto fire
                if !(*p).attackdown[ATK] || (*info).autofire[ATK] {
                    (*p).attackdown[ATK] = true;
                    (*p).flash = false;

                    if WeaponCanFire(p, ready_wp, ATK) {
                        GotoAttackState(p, ATK, true);
                    } else {
                        SwitchAway(p, ATK, (*info).specials[ATK] & WPSP_Trigger != 0);
                    }

                    return; // leave now
                }
            }
        }

        // reset memory of held buttons (must be done right here)
        if !fire_0 {
            (*p).attackdown[0] = false;
        }
        if !fire_1 {
            (*p).attackdown[1] = false;
        }

        // give that weapon a polish, soldier!
        if (*info).idle_state != S_NULL && (*p).idlewait >= (*info).idle_wait {
            if M_RandomTest((*info).idle_chance) {
                (*p).idlewait = 0;
                P_SetPspriteDeferred(p, ps_weapon, (*info).idle_state);
            } else {
                // wait another (idle_wait / 10) seconds before trying again
                (*p).idlewait = (*info).idle_wait * 9 / 10;
            }
        }

        // handle manual reload and fresh-ammo reload
        if !fire_0 && !fire_1 {
            for ATK in 0..2 {
                if (*info).attack_state[ATK] == S_NULL {
                    continue;
                }

                if (*info).specials[ATK] & WPSP_Fresh != 0
                    && (*info).clip_size[ATK] > 0
                    && !WeaponCanFire(p, ready_wp, ATK)
                    && WeaponCanReload(p, ready_wp, ATK, true)
                {
                    GotoReloadState(p, ATK);
                    break;
                }

                if (*p).cmd.extbuttons & EBT_RELOAD != 0
                    && (*info).clip_size[ATK] > 0
                    && (*info).specials[ATK] & WPSP_Manual != 0
                    && (*info).reload_state[ATK] != S_NULL
                {
                    let reload = WeaponCanReload(p, ready_wp, ATK, true);

                    // for discarding, we require a non-empty clip
                    if reload
                        && (*info).discard_state[ATK] != S_NULL
                        && WeaponCanFire(p, ready_wp, ATK)
                    {
                        (*p).weapons[ready_wp as usize].clip_size[ATK] = 0;
                        P_SetPspriteDeferred(p, ps_weapon, (*info).discard_state[ATK]);
                        break;
                    } else if reload {
                        GotoReloadState(p, ATK);
                        break;
                    }
                }
            } // for (ATK)
        } // (! fire_0 && ! fire_1)

        BobWeapon(p, info);
    }
}

/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_WeaponEmpty(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe { A_WeaponReady(mo) }
}

/// The player can re-fire the weapon without lowering it entirely.
///
/// -AJA- 1999/08/10: Reworked for multiple attacks.
unsafe fn DoReFire(mo: *mut mobj_t, ATK: usize) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;

        if (*p).pending_wp >= 0 || (*p).health <= 0.0 {
            GotoDownState(p);
            return;
        }

        let info = ready_info(p);

        (*p).remember_atk[ATK] = -1;

        // check for fire
        // (if a weaponchange is pending, let it go through instead)

        // -KM- 1999/01/31 Check for semiautomatic weapons.
        if ButtonDown(p, ATK) && (!(*p).attackdown[ATK] || (*info).autofire[ATK]) {
            (*p).refire += 1;
            (*p).flash = false;

            if WeaponCanFire(p, (*p).ready_wp, ATK) {
                GotoAttackState(p, ATK, false);
            } else {
                SwitchAway(p, ATK, (*info).specials[ATK] & WPSP_Trigger != 0);
            }
            return;
        }

        (*p).refire = if (*info).refire_inacc { 0 } else { 1 };

        if !WeaponCouldAutoFire(p, (*p).ready_wp, ATK) {
            SwitchAway(p, ATK, false);
        }
    }
}

/// If the player is still holding the fire button, continue, otherwise
/// return to the weapon ready states.
///
/// -AJA- 1999/08/18: written.
unsafe fn DoNoFire(mo: *mut mobj_t, ATK: usize, does_return: bool) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (psp, _) = action_sprite(p);

        if (*p).pending_wp >= 0 || (*p).health <= 0.0 {
            GotoDownState(p);
            return;
        }

        let info = ready_info(p);

        (*p).remember_atk[ATK] = -1;

        // check for fire
        //  (if a weaponchange is pending, let it go through instead)

        // -KM- 1999/01/31 Check for semiautomatic weapons.
        if ButtonDown(p, ATK) && (!(*p).attackdown[ATK] || (*info).autofire[ATK]) {
            (*p).refire += 1;
            (*p).flash = false;

            if !WeaponCanFire(p, (*p).ready_wp, ATK) {
                SwitchAway(p, ATK, (*info).specials[ATK] & WPSP_Trigger != 0);
            }
            return;
        }

        (*p).refire = if (*info).refire_inacc { 0 } else { 1 };
        (*p).remember_atk[ATK] = if does_return {
            (*(*psp).state).nextstate
        } else {
            -1
        };

        if WeaponCouldAutoFire(p, (*p).ready_wp, ATK) {
            GotoReadyState(p);
        } else {
            SwitchAway(p, ATK, false);
        }
    }
}

/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_WeaponKick(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (_, action_par) = action_sprite(p);

        if !level_flags.kicking {
            return;
        }

        let kick = if action_par.is_null() {
            0.05
        } else {
            *action_par.cast::<f32>()
        };

        (*p).deltaviewheight -= kick;
        (*p).kick_offset = kick;
    }
}

/// Check whether the player has used up the clip quantity of ammo.
/// If so, must reload.
///
/// For weapons with a clip, only reloads when clip_size is 0 (and
/// enough ammo available to fill it).  For non-clip weapons, reloads
/// when enough ammo exists in the "ammo bucket" (for NO_AMMO weapons,
/// it always reloads).
///
/// -KM- 1999/01/31 Check clip size.
/// -AJA- 1999/08/11: Reworked for new playerweapon_t field.
unsafe fn DoCheckReload(mo: *mut mobj_t, ATK: usize) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;

        if (*p).pending_wp >= 0 || (*p).health <= 0.0 {
            GotoDownState(p);
            return;
        }

        if WeaponCanReload(p, (*p).ready_wp, ATK, false) {
            GotoReloadState(p, ATK);
        } else if !WeaponCanFire(p, (*p).ready_wp, ATK) {
            SwitchAway(p, ATK, false);
        }
    }
}

/// Lowers current weapon, and changes weapon at bottom
///
/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_Lower(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (psp, _) = action_sprite(p);

        let info = ready_info(p);

        if (*p).zoom_fov > 0 {
            // In `LimitZoom' mode, disable any current zoom
            (*p).zoom_fov = general_zoom_fov();
        }

        (*psp).sy += LOWERSPEED;

        // Is already down.
        if (*info).specials[0] & WPSP_Animated == 0 && (*psp).sy < WEAPONBOTTOM - WEAPONTOP {
            return;
        }

        (*psp).sy = WEAPONBOTTOM - WEAPONTOP;

        // Player is dead, don't bring weapon back up.
        if (*p).playerstate == PST_DEAD || (*p).health <= 0.0 {
            (*p).ready_wp = WPSEL_None;
            (*p).pending_wp = WPSEL_NoChange;

            P_SetPsprite(p, ps_weapon, S_NULL, ptr::null_mut());
            return;
        }

        // handle weapons that were removed/upgraded while in use
        let weapon = &raw mut (*p).weapons[(*p).ready_wp as usize];
        if (*weapon).flags & PLWEP_Removing != 0 {
            (*weapon).flags &= !PLWEP_Removing;
            (*weapon).info = ptr::null_mut();

            // this should not happen, but handle it just in case
            if (*p).pending_wp == (*p).ready_wp {
                (*p).pending_wp = WPSEL_NoChange;
            }

            (*p).ready_wp = WPSEL_None;
        }

        // The old weapon has been lowered off the screen,
        // so change the weapon and start raising it

        if (*p).pending_wp == WPSEL_NoChange {
            (*p).ready_wp = WPSEL_None;
            P_SelectNewWeapon(p, -100, AM_DontCare);
        }

        P_BringUpWeapon(p);
    }
}

/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_Raise(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (psp, _) = action_sprite(p);

        let info = ready_info(p);

        (*psp).sy -= RAISESPEED;

        if (*psp).sy > 0.0 {
            return;
        }

        (*psp).sy = 0.0;

        // The weapon has been raised all the way,
        //  so change to the ready state.
        if (*info).empty_state != S_NULL && !WeaponCouldAutoFire(p, (*p).ready_wp, 0) {
            GotoEmptyState(p);
        } else {
            GotoReadyState(p);
        }
    }
}

/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_SetCrosshair(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (psp, _) = action_sprite(p);

        if (*(*psp).state).jumpstate == S_NULL {
            return; // show warning ??
        }

        P_SetPspriteDeferred(p, ps_crosshair, (*(*psp).state).jumpstate);
    }
}

/// The object at which the first attack of the weapon would aim.  Null if there is
/// none, or the action has no state to jump to.  The start of the next two
/// functions in C++.
unsafe fn crosshair_target(mo: *mut mobj_t) -> *mut mobj_t {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (psp, _) = action_sprite(p);

        if (*(*psp).state).jumpstate == S_NULL {
            return ptr::null_mut(); // show warning ?? error ???
        }

        let attack = (*ready_info(p)).attack[0];

        if attack.is_null() {
            return ptr::null_mut();
        }

        P_MapTargetAutoAim(mo, (*mo).angle, (*attack).range, true)
    }
}

/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_TargetJump(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        if crosshair_target(mo).is_null() {
            return;
        }

        A_SetCrosshair(mo);
    }
}

/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_FriendJump(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let obj = crosshair_target(mo);

        if obj.is_null() {
            return;
        }

        if (*obj).side & (*mo).side == 0 || (*obj).target == mo {
            return;
        }

        A_SetCrosshair(mo);
    }
}

unsafe fn DoGunFlash(mo: *mut mobj_t, ATK: usize) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;

        SYS_ASSERT!((*p).ready_wp >= 0);

        let info = ready_info(p);

        if !(*p).flash {
            (*p).flash = true;

            // the SHOOT actions already set the missile state of the object
            P_SetPspriteDeferred(p, ps_flash, (*info).flash_state[ATK]);
        }
    }
}

/// The name of a weapon, for error messages.
unsafe fn weapon_name(info: *const weapondef_c) -> String {
    // SAFETY: see above
    unsafe {
        let name = (*info).name.data;
        if name.is_null() {
            return String::new();
        }
        CStr::from_ptr(name).to_string_lossy().into_owned()
    }
}

unsafe fn DoWeaponShoot(mo: *mut mobj_t, ATK: usize) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (_, action_par) = action_sprite(p);

        SYS_ASSERT!((*p).ready_wp >= 0);

        let weapon = &raw mut (*p).weapons[(*p).ready_wp as usize];
        let info = (*weapon).info;
        let mut attack = (*info).attack[ATK];

        // -AJA- 1999/08/10: Multiple attack support.
        if !action_par.is_null() {
            attack = action_par.cast();
        }

        if attack.is_null() {
            I_Error(&format!(
                "Weapon [{}] missing attack for {} action.\n",
                weapon_name(info),
                if ATK != 0 { "SECSHOOT" } else { "SHOOT" }
            ));
        }

        // Some do not need ammunition anyway.
        // Return if current ammunition sufficient.
        if !WeaponCanFire(p, (*p).ready_wp, ATK) {
            return;
        }

        let ATK_orig = ATK;
        let ATK = if (*info).shared_clip { 0 } else { ATK };

        let ammo = (*info).ammo[ATK];

        // Minimal amount for one shot varies.
        let count = (*info).ammopershot[ATK];

        if (*info).clip_size[ATK] > 0 {
            (*weapon).clip_size[ATK] -= count;
            SYS_ASSERT!((*weapon).clip_size[ATK] >= 0);
        } else if ammo != AM_NoAmmo {
            (*p).ammo[ammo as usize].num -= count;
            SYS_ASSERT!((*p).ammo[ammo as usize].num >= 0);
        }

        P_PlayerAttack(mo, attack);

        if level_flags.kicking && ATK == 0 {
            (*p).deltaviewheight -= (*info).kick;
            (*p).kick_offset = (*info).kick;
        }

        if !(*mo).target.is_null() {
            if !(*info).hit.is_null() {
                start_sound(p, (*info).hit);
            }

            if (*info).feedback {
                (*mo).flags |= MF_JUSTATTACKED;
            }
        } else if !(*info).engaged.is_null() {
            start_sound(p, (*info).engaged);
        }

        // show the player making the shot/attack...
        let mo_info = (*mo).info;
        if (*attack).attackstyle == ATK_CLOSECOMBAT && (*mo_info).melee_state != S_NULL {
            P_SetMobjStateDeferred(mo, (*mo_info).melee_state, 0);
        } else if (*mo_info).missile_state != S_NULL {
            P_SetMobjStateDeferred(mo, (*mo_info).missile_state, 0);
        }

        let ATK = ATK_orig;

        if (*info).flash_state[ATK] != S_NULL && !(*p).flash {
            (*p).flash = true;
            P_SetPspriteDeferred(p, ps_flash, (*info).flash_state[ATK]);
        }

        // wake up monsters
        if (*info).specials[ATK] & WPSP_SilentToMon == 0 && (*attack).flags & AF_SilentToMon == 0 {
            P_NoiseAlert(p);
        }

        (*p).idlewait = 0;
    }
}

/// Used for ejecting shells (or other effects).
///
/// -AJA- 1999/09/10: written.
///
/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_WeaponEject(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (_, action_par) = action_sprite(p);

        let info = ready_info(p);
        let mut attack = (*info).eject_attack;

        if !action_par.is_null() {
            attack = action_par.cast();
        }

        if attack.is_null() {
            let name = weapon_name(info);
            I_Error(&format!(
                "Weapon [{name}] missing attack for EJECT action.\n"
            ));
        }

        P_PlayerAttack(mo, attack);
    }
}

/// Generate an arbitrary sound from this weapon.
///
/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_WeaponPlaySound(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (_, sound) = action_sprite(p);

        if sound.is_null() {
            M_WarnError(c"A_WeaponPlaySound: missing sound name !\n".as_ptr());
            return;
        }

        start_sound(p, sound.cast());
    }
}

/// kill any current sound from this weapon
///
/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_WeaponKillSound(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe { S_StopFX(mo.cast()) }
}

/// Actions which only call another function, or do very little.
macro_rules! small_actions {
    ($($name:ident($mo:ident) $body:block)*) => {
        $(
            /// # Safety
            ///
            /// The object must have a player.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $name($mo: *mut mobj_t) {
                // SAFETY: see above
                unsafe { $body }
            }
        )*
    };
}

small_actions! {
    A_ReFire(mo) { DoReFire(mo, 0) }
    A_ReFireSA(mo) { DoReFire(mo, 1) }

    A_NoFire(mo) { DoNoFire(mo, 0, false) }
    A_NoFireSA(mo) { DoNoFire(mo, 1, false) }
    A_NoFireReturn(mo) { DoNoFire(mo, 0, true) }
    A_NoFireReturnSA(mo) { DoNoFire(mo, 1, true) }

    A_CheckReload(mo) { DoCheckReload(mo, 0) }
    A_CheckReloadSA(mo) { DoCheckReload(mo, 1) }

    A_GunFlash(mo) { DoGunFlash(mo, 0) }
    A_GunFlashSA(mo) { DoGunFlash(mo, 1) }

    A_WeaponShoot(mo) { DoWeaponShoot(mo, 0) }
    A_WeaponShootSA(mo) { DoWeaponShoot(mo, 1) }

    A_SFXWeapon1(mo) { start_sound((*mo).player, (*ready_info((*mo).player)).sound1) }
    A_SFXWeapon2(mo) { start_sound((*mo).player, (*ready_info((*mo).player)).sound2) }
    A_SFXWeapon3(mo) { start_sound((*mo).player, (*ready_info((*mo).player)).sound3) }

    //
    // These three routines make a flash of light when a weapon fires.
    //
    A_Light0(mo) { (*(*mo).player).extralight = 0 }
    A_Light1(mo) { (*(*mo).player).extralight = 1 }
    A_Light2(mo) { (*(*mo).player).extralight = 2 }

    A_WeaponEnableRadTrig(mo) { set_rad_trig(mo, false) }
    A_WeaponDisableRadTrig(mo) { set_rad_trig(mo, true) }

    A_WeaponUnzoom(mo) { (*(*mo).player).zoom_fov = 0 }
}

/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_WeaponJump(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (psp, action_par) = action_sprite(p);

        if action_par.is_null() {
            let name = (*ready_info(p)).name.data;
            M_WarnError(
                c"JUMP used in weapon [%s] without a label !\n".as_ptr(),
                name,
            );
            return;
        }

        // `act_jump_info_t` in cpp/ddf/main.h
        let chance = *action_par.cast::<f32>();

        SYS_ASSERT!(chance >= 0.0);
        SYS_ASSERT!(chance <= 1.0);

        if P_RandomTest(chance) {
            (*psp).next_state = state_or_null((*(*psp).state).jumpstate);
        }
    }
}

/// The translucency which is the parameter of an action.
unsafe fn translucency_parameter(action_par: *mut c_void, default: f32) -> f32 {
    if action_par.is_null() {
        return default;
    }
    // SAFETY: see above
    unsafe { *action_par.cast::<f32>() }.min(1.0).max(0.0)
}

/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_WeaponTransSet(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let (psp, action_par) = action_sprite((*mo).player);
        let value = translucency_parameter(action_par, VISIBLE);

        (*psp).visibility = value;
        (*psp).vis_target = value;
    }
}

/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_WeaponTransFade(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let (psp, action_par) = action_sprite((*mo).player);

        (*psp).vis_target = translucency_parameter(action_par, INVISIBLE);
    }
}

/// `A_WeaponEnableRadTrig` and `A_WeaponDisableRadTrig`.
unsafe fn set_rad_trig(mo: *mut mobj_t, disable: bool) {
    // SAFETY: see above
    unsafe {
        let (_, action_par) = action_sprite((*mo).player);

        if !action_par.is_null() {
            let tag = *action_par.cast::<c_int>();
            RAD_EnableByTag(mo, tag, disable);
        }
    }
}

/// # Safety
///
/// The object must have a player.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn A_WeaponSetSkin(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let p = (*mo).player;
        let (_, action_par) = action_sprite(p);

        SYS_ASSERT!((*p).ready_wp >= 0);

        if !action_par.is_null() {
            let skin = *action_par.cast::<c_int>();

            if !(0..=9).contains(&skin) {
                let name = weapon_name(ready_info(p));
                I_Error(&format!(
                    "Weapon [{name}]: Bad skin number {skin} in SET_SKIN action.\n"
                ));
            }

            (*p).weapons[(*p).ready_wp as usize].model_skin = skin;
        }
    }
}
