//! Player related stuff.
//!
//! Bobbing POV/weapon, movement.
//! Pending weapon.
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_user.cc`.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::cell::Cell;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::ptr;

use log::debug;

use crate::bridge::I_Error;
use crate::m_math::{M_ATan, M_Cos, M_Sin, M_Tan, angle_t};
use crate::play::SYS_ASSERT;
use crate::play::constants::{
    ANG45, ANG90, ANG180, BT_CHANGE, BT_USE, BT_WEAPONMASK, BT_WEAPONSHIFT, CF_NOCLIP, EBT_ACTION1,
    EBT_ACTION2, EBT_CENTER, EBT_ZOOM, PST_DEAD, PST_LIVE, PST_REBORN, S_NULL, SNCAT_Opponent,
    SNCAT_Player, TICRATE, WPSEL_NoChange, WPSEL_None,
};
use crate::play::cpp::{
    DDF_WeaponIsUpgrade, E_BuildTiccmd, S_StartFX, bridge_colourmap, bridge_delete_player,
    bridge_language, bridge_language_is_valid, bridge_new_player, bridge_sfx, bridge_weapondef,
    bridge_weapondef_count, bridge_zoom_fov, consoleplayer, deathmatch, displayplayer, gametic,
    level_flags, numbots, numplayers, players, states,
};
use crate::play::ddf::line::KF_NONE;
use crate::play::ddf::sfx_t;
use crate::play::ddf::thing::{
    AM_DontCare, AM_NoAmmo, EF_CROUCHING, MF_FUZZY, MF_JUSTATTACKED, MF_NOCLIP, PW_Infrared,
    PW_Invulnerable, PW_Jetpack, PW_NightVision, PW_PartInvis, mobjtype_c,
};
use crate::play::ddf::weapon::weapondef_c;
use crate::play::e_player::{
    BACKUPTICS, MAX_PLAYNAME, MAXPLAYERS, MAXWEAPONS, NUMAMMO, NUMARMOUR, NUMPOWERS, player_t,
    playerammo_t, playerweapon_t, ticcmd_t,
};
use crate::play::p_bot::P_BotCreate;
use crate::play::p_inter::P_GiveBenefitList;
use crate::play::p_map::{P_ChangeThingSize, P_UseLines};
use crate::play::p_maputl::P_ApproxSlope;
use crate::play::p_mobj::{P_MobjFindLabel, P_SetMobjStateDeferred};
use crate::play::p_spec::P_PlayerInSpecialSector;
use crate::play::p_tick::leveltime;
use crate::play::p_weapon::{
    P_CheckWeaponSprite, P_DesireWeaponChange, P_DropWeapon, P_MovePsprites, P_NextPrevWeapon,
    P_SelectNewWeapon, P_TryFillNewWeapon, PLWEP_Removing,
};
use crate::play::r_misc::R_PointToAngle;
use crate::random::P_ReadRandomState;

const MAXBOB: f32 = 16.0;

const ZOOM_ANGLE_DIV: i16 = 4;

// From cpp/src/p_local.h

const CROUCH_SLOWDOWN: f32 = 0.5;

/// 75 degrees, with `FLOAT_2_ANG` of cpp/ddf/types.h.
const MLOOK_LIMIT: angle_t = (75.0_f32 / 360.0 * 4294967296.0) as angle_t;

// From cpp/ddf/types.h

const ANG1: angle_t = 0x00B6_0B61;
const ANG5: angle_t = ANG45 / 9;
const ANG_MAX: angle_t = 0xffff_ffff;

/// past and future, from cpp/src/n_network.h
const MP_SAVETICS: c_int = 6;

// From cpp/src/e_player.h

const EFFECT_MAX_TIME: c_int = 5 * TICRATE;

// From cpp/src/e_ticcmd.h

const BT_NEXT_WEAPON: c_int = 14;
const BT_PREV_WEAPON: c_int = 15;

/// The sounds of the jetpack.
#[derive(Clone, Copy)]
struct JetpackSounds {
    sfx_jpidle: *mut sfx_t,
    sfx_jpmove: *mut sfx_t,
    sfx_jprise: *mut sfx_t,
    sfx_jpdown: *mut sfx_t,
    sfx_jpflow: *mut sfx_t,
}

const NO_SOUNDS: JetpackSounds = JetpackSounds {
    sfx_jpidle: ptr::null_mut(),
    sfx_jpmove: ptr::null_mut(),
    sfx_jprise: ptr::null_mut(),
    sfx_jpdown: ptr::null_mut(),
    sfx_jpflow: ptr::null_mut(),
};

thread_local! {
    static JETPACK_SOUNDS: Cell<JetpackSounds> = const { Cell::new(NO_SOUNDS) };
}

// All unsafe functions below have the same condition.  The public ones repeat it.
//
// # Safety
//
// The level must be loaded, and the player must exist and have an object.

/// The category of the sounds of a player.
unsafe fn sfx_category(player: *const player_t) -> c_int {
    // SAFETY: see above
    unsafe {
        if ptr::eq(player, players[consoleplayer as usize]) {
            SNCAT_Player
        } else {
            SNCAT_Opponent
        }
    }
}

/// C++ also had a debug message here, which was turned off.
unsafe fn CalcHeight(player: *mut player_t) {
    // SAFETY: see above
    unsafe {
        let mo = (*player).mo;
        let info = (*mo).info;

        let onground = (*mo).z <= (*mo).floorz;

        if (*mo).height < ((*info).height + (*info).crouchheight) / 2.0 {
            (*mo).extendedflags |= EF_CROUCHING;
        } else {
            (*mo).extendedflags &= !EF_CROUCHING;
        }

        (*player).std_viewheight = (*mo).height * (*info).viewheight;

        // calculate the walking / running height adjustment.

        let mut bob_z: f32 = 0.0;

        // Regular movement bobbing
        // (needs to be calculated for gun swing even if not on ground).
        // -AJA- Moved up here, to prevent weapon jumps when running down
        // stairs.

        (*player).bob = ((*mo).mom.x * (*mo).mom.x + (*mo).mom.y * (*mo).mom.y) / 8.0;

        if (*player).bob > MAXBOB {
            (*player).bob = MAXBOB;
        }

        // ----CALCULATE BOB EFFECT----
        if (*player).playerstate == PST_LIVE && onground {
            let angle = (ANG90 / 5).wrapping_mul(leveltime as angle_t);

            bob_z = (*player).bob / 2.0 * (*info).bobbing * M_Sin(angle);
        }

        // ----CALCULATE VIEWHEIGHT----
        if (*player).playerstate == PST_LIVE {
            (*player).viewheight += (*player).deltaviewheight;

            if (*player).viewheight > (*player).std_viewheight {
                (*player).viewheight = (*player).std_viewheight;
                (*player).deltaviewheight = 0.0;
            } else if (*player).viewheight < (*player).std_viewheight / 2.0 {
                (*player).viewheight = (*player).std_viewheight / 2.0;

                if (*player).deltaviewheight <= 0.0 {
                    (*player).deltaviewheight = 0.01;
                }
            }

            if (*player).deltaviewheight != 0.0 {
                // use a weird number to minimise chance of hitting
                // zero when deltaviewheight goes neg -> positive.
                (*player).deltaviewheight += 0.24162;
            }
        }

        // don't apply bobbing when jumping, but have a smooth
        // transition at the end of the jump.
        if (*player).jumpwait > 0 {
            if (*player).jumpwait >= 6 {
                bob_z = 0.0;
            } else {
                bob_z = (f64::from(bob_z) * (f64::from(6 - (*player).jumpwait) / 6.0)) as f32;
            }
        }

        (*player).viewz = (*player).viewheight + bob_z;
    }
}

/// # Safety
///
/// The player must exist and have an object.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_PlayerJump(pl: *mut player_t, _dz: f32, wait: c_int) {
    // SAFETY: see above
    unsafe {
        let mo = (*pl).mo;

        (*mo).mom.z += (*(*mo).info).jumpheight / 1.4;

        if (*pl).jumpwait < wait {
            (*pl).jumpwait = wait;
        }

        // enter the JUMP states (if present)
        let jump_st = P_MobjFindLabel(mo, c"JUMP".as_ptr());
        if jump_st != S_NULL {
            P_SetMobjStateDeferred(mo, jump_st, 0);
        }

        // -AJA- 1999/09/11: New JUMP_SOUND for ddf.
        let sound = (*(*mo).info).jump_sound;
        if !sound.is_null() {
            S_StartFX(sound, sfx_category(pl), mo.cast(), 0);
        }
    }
}

unsafe fn MovePlayer(player: *mut player_t) {
    // SAFETY: see above
    unsafe {
        let mo = (*player).mo;
        let info = (*mo).info;

        let onground = (*mo).z <= (*mo).floorz;
        let onladder = (*mo).on_ladder >= 0;

        let swimming = (*player).swimming;
        let flying = (*player).powers[PW_Jetpack as usize] > 0.0 && !swimming;
        let jumping = (*player).jumpwait > 0;
        let crouching = (*mo).extendedflags & EF_CROUCHING != 0;

        let cmd = &raw mut (*player).cmd;

        if (*player).zoom_fov > 0 {
            (*cmd).angleturn /= ZOOM_ANGLE_DIV;
        }

        (*mo).angle = (*mo)
            .angle
            .wrapping_sub((c_int::from((*cmd).angleturn) << 16) as angle_t);

        // EDGE Feature: Vertical Look (Mlook)
        //
        // -ACB- 1998/07/02 New Code used, rerouted via Ticcmd
        // -ACB- 1998/07/27 Used defines for look limits.
        //
        if level_flags.mlook {
            if (*player).zoom_fov > 0 {
                (*cmd).mlookturn /= ZOOM_ANGLE_DIV;
            }

            let mut V = (*mo)
                .vertangle
                .wrapping_add((c_int::from((*cmd).mlookturn) << 16) as angle_t);

            if V < ANG180 && V > MLOOK_LIMIT {
                V = MLOOK_LIMIT;
            } else if V >= ANG180 && V < ANG_MAX - MLOOK_LIMIT {
                V = ANG_MAX - MLOOK_LIMIT;
            }

            (*mo).vertangle = V;
        } else {
            (*mo).vertangle = 0;
        }

        // EDGE Feature: Vertical Centering
        //
        // -ACB- 1998/07/02 Re-routed via Ticcmd
        //
        if (*cmd).extbuttons & EBT_CENTER != 0 {
            (*mo).vertangle = 0;
        }

        // compute XY and Z speeds, taking swimming (etc) into account
        // (we try to swim in view direction -- assumes no gravity).

        let mut base_xy_speed = (*mo).speed / 32.0;
        let mut base_z_speed = (*mo).speed / 64.0;

        // Do not let the player control movement if not onground.
        // -MH- 1998/06/18  unless he has the JetPack!

        if !(onground || onladder || swimming || flying) {
            base_xy_speed /= 16.0;
        }

        if !(onladder || swimming || flying) {
            base_z_speed /= 16.0;
        }

        // move slower when crouching
        if crouching {
            base_xy_speed *= CROUCH_SLOWDOWN;
        }

        let dx = M_Cos((*mo).angle);
        let dy = M_Sin((*mo).angle);

        let mut eh: f32 = 1.0;
        let mut ev: f32 = 0.0;

        if swimming || flying {
            let slope = M_Tan((*mo).vertangle);

            let hyp = f64::from(1.0 + slope * slope).sqrt() as f32;

            eh = 1.0 / hyp;
            ev = slope / hyp;
        }

        // compute movement vectors

        let F_vec: [f32; 3] = [
            eh * dx * base_xy_speed,
            eh * dy * base_xy_speed,
            ev * base_z_speed,
        ];

        let S_vec: [f32; 3] = [dy * base_xy_speed, -dx * base_xy_speed, 0.0];

        let U_vec: [f32; 3] = [
            -ev * dx * base_xy_speed,
            -ev * dy * base_xy_speed,
            eh * base_z_speed,
        ];

        let forwardmove = f32::from((*cmd).forwardmove);
        let sidemove = f32::from((*cmd).sidemove);
        let upwardmove = f32::from((*cmd).upwardmove);

        let thrust =
            |i: usize| F_vec[i] * forwardmove + S_vec[i] * sidemove + U_vec[i] * upwardmove;

        (*mo).mom.x += thrust(0);
        (*mo).mom.y += thrust(1);

        if flying || swimming || !onground || onladder {
            (*mo).mom.z += thrust(2);
        }

        let moves = (*cmd).forwardmove != 0 || (*cmd).sidemove != 0;

        if flying && !swimming {
            let sounds = JETPACK_SOUNDS.get();
            let start = |sound: *mut sfx_t| S_StartFX(sound, sfx_category(player), mo.cast(), 0);

            if (*player).powers[PW_Jetpack as usize] <= (5 * TICRATE) as f32 {
                if leveltime & 10 == 0 {
                    start(sounds.sfx_jpflow); // fuel low
                }
            } else if (*cmd).upwardmove > 0 {
                start(sounds.sfx_jprise);
            } else if (*cmd).upwardmove < 0 {
                start(sounds.sfx_jpdown);
            } else if moves {
                start(if onground {
                    sounds.sfx_jpidle
                } else {
                    sounds.sfx_jpmove
                });
            } else {
                start(sounds.sfx_jpidle);
            }
        }

        if ptr::eq((*mo).state, states.add((*info).idle_state as usize))
            && !jumping
            && !flying
            && (onground || swimming)
            && moves
        {
            // enter the CHASE (i.e. walking) states
            if (*info).chase_state != S_NULL {
                P_SetMobjStateDeferred(mo, (*info).chase_state, 0);
            }
        }

        // EDGE Feature: Jump Code
        //
        // -ACB- 1998/08/09 Check that jumping is allowed in the currmap
        //                  Make player pause before jumping again

        if level_flags.jump
            && (*info).jumpheight > 0.0
            && (*cmd).upwardmove > 4
            && !jumping
            && !crouching
            && !swimming
            && !flying
            && onground
            && !onladder
        {
            P_PlayerJump(player, (*info).jumpheight / 1.4, (*info).jump_delay);
        }

        // EDGE Feature: Crouching

        if level_flags.crouch
            && (*info).crouchheight > 0.0
            && (*cmd).upwardmove < -4
            && !(*player).wet_feet
            && !jumping
            && onground
        // NB: no ladder check, onground is sufficient
        {
            if (*mo).height > (*info).crouchheight {
                (*mo).height = ((*mo).height - 2.0).max((*info).crouchheight);

                // update any things near the player
                P_ChangeThingSize(mo);

                (*(*mo).player).deltaviewheight = -1.0;
            }
        } else {
            // STAND UP
            if (*mo).height < (*info).height {
                // prevent standing up inside a solid area
                if (*mo).flags & MF_NOCLIP != 0 || (*mo).z + (*mo).height + 2.0 <= (*mo).ceilingz {
                    (*mo).height = ((*mo).height + 2.0).min((*info).height);

                    // update any things near the player
                    P_ChangeThingSize(mo);

                    (*(*mo).player).deltaviewheight = 1.0;
                }
            }
        }

        // EDGE Feature: Zooming
        //
        if (*cmd).extbuttons & EBT_ZOOM != 0 {
            let mut fov = 0;

            if (*player).zoom_fov == 0 {
                if !((*player).ready_wp < 0 || (*player).pending_wp >= 0) {
                    fov = (*(*player).weapons[(*player).ready_wp as usize].info).zoom_fov as c_int;
                }

                // In `LimitZoom' mode, only allow zooming if weapon supports it
                if fov <= 0 && !level_flags.limit_zoom {
                    fov = bridge_zoom_fov();
                }
            }

            (*player).zoom_fov = fov;
        }
    }
}

/// Turns a part of this angle, `limit` at most.  C++ has this code twice.
fn death_turn(delta: angle_t, limit: angle_t) -> angle_t {
    let delta = if delta < ANG180 {
        delta / 5
    } else {
        (delta.wrapping_neg() / 5).wrapping_neg()
    };

    if delta > limit && delta < limit.wrapping_neg() {
        if delta < ANG180 {
            limit
        } else {
            limit.wrapping_neg()
        }
    } else {
        delta
    }
}

/// fall on your face when dying.
unsafe fn DeathThink(player: *mut player_t) {
    // SAFETY: see above
    unsafe {
        let mo = (*player).mo;

        // -AJA- 1999/12/07: don't die mid-air.
        (*player).powers[PW_Jetpack as usize] = 0.0;

        P_MovePsprites(player);

        // fall to the ground
        if (*player).viewheight > (*player).std_viewheight {
            (*player).viewheight -= 1.0;
        } else if (*player).viewheight < (*player).std_viewheight {
            (*player).viewheight = (*player).std_viewheight;
        }

        (*player).deltaviewheight = 0.0;
        (*player).kick_offset = 0.0;

        CalcHeight(player);

        let attacker = (*player).attacker;

        if !attacker.is_null() && attacker != mo {
            let dx = (*attacker).x - (*mo).x;
            let dy = (*attacker).y - (*mo).y;
            let dz = ((*attacker).z + (*attacker).height / 2.0) - ((*mo).z + (*player).viewheight);

            let angle = R_PointToAngle(0.0, 0.0, dx, dy);
            let delta = angle.wrapping_sub((*mo).angle);

            let slope = P_ApproxSlope(dx, dy, dz).max(-1.7).min(1.7);
            let delta_s = M_ATan(slope).wrapping_sub((*mo).vertangle);

            let is_small = |angle: angle_t| angle <= ANG1 / 2 || angle >= (ANG1 / 2).wrapping_neg();

            if is_small(delta) && is_small(delta_s) {
                // Looking at killer, so fade damage flash down.
                (*mo).angle = angle;
                (*mo).vertangle = M_ATan(slope);

                if (*player).damagecount > 0 {
                    (*player).damagecount -= 1;
                }
            } else {
                (*mo).angle = (*mo).angle.wrapping_add(death_turn(delta, ANG5));
                (*mo).vertangle = (*mo).vertangle.wrapping_add(death_turn(delta_s, ANG5 / 2));

                if (*player).damagecount != 0 && leveltime % 3 == 0 {
                    (*player).damagecount -= 1;
                }
            }
        } else if (*player).damagecount > 0 {
            (*player).damagecount -= 1;
        }

        // -AJA- 1999/08/07: Fade out armor points too.
        if (*player).bonuscount != 0 {
            (*player).bonuscount -= 1;
        }

        P_UpdatePowerups(player);

        // lose the zoom when dead
        (*player).zoom_fov = 0;

        if deathmatch >= 3 && (*mo).movecount > (*(*mo).info).respawntime {
            return;
        }

        if (*player).cmd.buttons & BT_USE != 0 {
            (*player).playerstate = PST_REBORN;
        }
    }
}

unsafe fn P_UpdatePowerups(player: *mut player_t) {
    // SAFETY: see above
    unsafe {
        let limit = if (*player).playerstate == PST_DEAD {
            1.0 // TICRATE * 5;
        } else {
            f32::MAX
        };

        for pw in 0..NUMPOWERS {
            let qty_r = (*player).powers[pw];

            // -ACB- 2004/02/04 Negative values last a level
            if qty_r < 0.0 {
                continue;
            }

            (*player).powers[pw] = if qty_r > limit {
                limit
            } else if qty_r > 1.0 {
                qty_r - 1.0
            } else if qty_r > 0.0 && (*player).keep_powers & (1 << pw) != 0 {
                -1.0
            } else {
                0.0
            };
        }

        let mo = (*player).mo;
        let invisible = (*player).powers[PW_PartInvis as usize];

        if invisible >= 128.0 || invisible % 16.0 >= 8.0 {
            (*mo).flags |= MF_FUZZY;
        } else {
            (*mo).flags &= !MF_FUZZY;
        }

        // Handling colourmaps.
        //
        // -AJA- 1999/07/10: Updated for colmap.ddf.
        //
        // !!! FIXME: overlap here with stuff in rgl_fx.cpp.

        (*player).effect_colourmap = ptr::null();
        (*player).effect_left = 0;

        let effect_time = |s: f32| (s as c_int).min(EFFECT_MAX_TIME);

        let invulnerable = (*player).powers[PW_Invulnerable as usize];
        let infrared = (*player).powers[PW_Infrared as usize];
        let night_vision = (*player).powers[PW_NightVision as usize];

        if invulnerable > 0.0 {
            // -ACB- FIXME!!! Catch lookup failure!
            (*player).effect_colourmap = bridge_colourmap(c"ALLWHITE".as_ptr());
            (*player).effect_left = effect_time(invulnerable);
        } else if infrared > 0.0 {
            (*player).effect_left = effect_time(infrared);
        } else if night_vision > 0.0 {
            // -ACB- 1998/07/15 NightVision Code

            // -ACB- FIXME!!! Catch lookup failure!
            (*player).effect_colourmap = bridge_colourmap(c"ALLGREEN".as_ptr());
            (*player).effect_left = effect_time(night_vision);
        }
    }
}

/// Does the thinking of the console player, i.e. read from input
///
/// # Safety
///
/// The player and the command must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ConsolePlayerBuilder(
    pl: *const player_t,
    _data: *mut c_void,
    dest: *mut ticcmd_t,
) {
    // SAFETY: see above
    unsafe {
        E_BuildTiccmd(dest);

        (*dest).player_idx = (*pl).pnum as i16;
    }
}

unsafe fn MakeConsistency(pl: *const player_t) -> i16 {
    // SAFETY: see above
    unsafe {
        let mut result = 0;

        let mo = (*pl).mo;
        if !mo.is_null() {
            result = ((*mo).x - (*mo).y + (*mo).z) as c_int as u16;
        }

        (result ^ P_ReadRandomState() as u16) as i16
    }
}

/// # Safety
///
/// The player must exist.
pub unsafe fn P_PlayerSwitchWeapon(player: *mut player_t, choice: *mut weapondef_c) -> bool {
    // SAFETY: see above
    unsafe {
        // see if player owns this kind of weapon
        let Some(pw_index) = owned_weapon(player, choice) else {
            return false;
        };

        // ignore this choice if it the same as the current weapon
        let ready_wp = (*player).ready_wp;
        if ready_wp >= 0 && choice == (*player).weapons[ready_wp as usize].info {
            return false;
        }

        (*player).pending_wp = pw_index as c_int;

        true
    }
}

/// The place where the player has this weapon.
unsafe fn owned_weapon(player: *const player_t, info: *const weapondef_c) -> Option<usize> {
    (0..MAXWEAPONS).find(|&i| {
        // SAFETY: see above
        let weapon = unsafe { (*player).weapons[i] };

        weapon.owned && ptr::eq(weapon.info, info)
    })
}

/// C++ also had code which wrote the touch list of the player, which was turned off.
///
/// # Safety
///
/// The player must exist and have an object in a loaded level.
pub unsafe fn P_PlayerThink(player: *mut player_t) {
    // SAFETY: see above
    unsafe {
        let mo = (*player).mo;
        SYS_ASSERT!(!mo.is_null());

        // `isRemoved` in C++
        if !(*player).attacker.is_null() && (*(*player).attacker).state.is_null() {
            (*player).attacker = ptr::null_mut();
        }

        if (*player).damagecount <= 0 {
            (*player).damage_pain = 0.0;
        }

        (*player).consistency[(gametic % (MP_SAVETICS * 2)) as usize] = MakeConsistency(player);

        // fixme: do this in the cheat code
        if (*player).cheats & CF_NOCLIP != 0 {
            (*mo).flags |= MF_NOCLIP;
        } else {
            (*mo).flags &= !MF_NOCLIP;
        }

        // chain saw run forward
        let cmd = &raw mut (*player).cmd;
        if (*mo).flags & MF_JUSTATTACKED != 0 {
            (*cmd).angleturn = 0;
            (*cmd).forwardmove = 64;
            (*cmd).sidemove = 0;
            (*mo).flags &= !MF_JUSTATTACKED;
        }

        if (*player).playerstate == PST_DEAD {
            DeathThink(player);
            return;
        }

        // Move/Look around.  Reactiontime is used to prevent movement for a
        // bit after a teleport.

        if (*mo).reactiontime != 0 {
            (*mo).reactiontime -= 1;
        } else {
            MovePlayer(player);
        }

        CalcHeight(player);

        let sector = (*(*mo).subsector).sector;

        if !(*(*mo).props).special.is_null() || (*sector).exfloor_used > 0 || (*player).underwater {
            P_PlayerInSpecialSector(player, sector);
        }

        // Check for weapon change.
        if (*cmd).buttons & BT_CHANGE != 0 {
            // The actual changing of the weapon is done when the weapon
            // psprite can do it (read: not in the middle of an attack).

            let key = c_int::from(((*cmd).buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT);

            if key == BT_NEXT_WEAPON {
                P_NextPrevWeapon(player, 1);
            } else if key == BT_PREV_WEAPON {
                P_NextPrevWeapon(player, -1);
            } else {
                /* numeric key */
                P_DesireWeaponChange(player, key);
            }
        }

        // check for use
        if (*cmd).buttons & BT_USE != 0 {
            if !(*player).usedown {
                P_UseLines(player);
                (*player).usedown = true;
            }
        } else {
            (*player).usedown = false;
        }

        (*player).actiondown[0] = (*cmd).extbuttons & EBT_ACTION1 != 0;
        (*player).actiondown[1] = (*cmd).extbuttons & EBT_ACTION2 != 0;

        // decrement jumpwait counter
        if (*player).jumpwait > 0 {
            (*player).jumpwait -= 1;
        }

        if (*player).splashwait > 0 {
            (*player).splashwait -= 1;
        }

        // cycle psprites
        P_MovePsprites(player);

        // Counters, time dependend power ups.

        P_UpdatePowerups(player);

        if (*player).damagecount > 0 {
            (*player).damagecount -= 1;
        }

        if (*player).bonuscount > 0 {
            (*player).bonuscount -= 1;
        }

        if (*player).grin_count > 0 {
            (*player).grin_count -= 1;
        }

        if (*player).attackdown[0] || (*player).attackdown[1] {
            (*player).attackdown_count += 1;
        } else {
            (*player).attackdown_count = 0;
        }

        (*player).kick_offset /= 1.6;
    }
}

/// # Safety
///
/// Nothing may use the list of players at the same time.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_CreatePlayer(pnum: c_int, is_bot: bool) {
    // SAFETY: see above
    unsafe {
        SYS_ASSERT!(0 <= pnum && (pnum as usize) < MAXPLAYERS);

        if !players[pnum as usize].is_null() {
            I_Error(&format!("P_CreatePlayer: {pnum} already there"));
        }

        // all fields are 0
        let p = bridge_new_player();

        (*p).pnum = pnum;
        (*p).playerstate = PST_DEAD;

        players[pnum as usize] = p;

        numplayers += 1;
        if is_bot {
            numbots += 1;
        }

        // determine name
        let reference = CString::new(format!("Player{}Name", pnum + 1)).unwrap_or_default();

        let name = if bridge_language_is_valid(reference.as_ptr()) {
            CStr::from_ptr(bridge_language(reference.as_ptr()))
                .to_bytes()
                .to_vec()
        } else {
            // -ES- Default to player##
            format!("Player{}", pnum + 1).into_bytes()
        };

        // the last character stays 0
        for (i, character) in name.into_iter().take(MAX_PLAYNAME - 1).enumerate() {
            (*p).playername[i] = character as c_char;
        }

        if is_bot {
            P_BotCreate(p, false);
        }

        (*p).consistency = [-1; BACKUPTICS];

        if JETPACK_SOUNDS.get().sfx_jpidle.is_null() {
            JETPACK_SOUNDS.set(JetpackSounds {
                sfx_jpidle: bridge_sfx(c"JPIDLE".as_ptr()),
                sfx_jpmove: bridge_sfx(c"JPMOVE".as_ptr()),
                sfx_jprise: bridge_sfx(c"JPRISE".as_ptr()),
                sfx_jpdown: bridge_sfx(c"JPDOWN".as_ptr()),
                sfx_jpflow: bridge_sfx(c"JPFLOW".as_ptr()),
            });
        }
    }
}

/// # Safety
///
/// Nothing may use a player afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_DestroyAllPlayers() {
    // SAFETY: see above
    unsafe {
        for pnum in 0..MAXPLAYERS {
            if players[pnum].is_null() {
                continue;
            }

            bridge_delete_player(players[pnum]);

            players[pnum] = ptr::null_mut();
        }

        numplayers = 0;
        numbots = 0;

        consoleplayer = -1;
        displayplayer = -1;
    }

    JETPACK_SOUNDS.set(NO_SOUNDS);
}

/// Must be called as soon as the player has received or lost
/// a weapon.  Updates the status bar icons.
///
/// # Safety
///
/// The player must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_UpdateAvailWeapons(p: *mut player_t) {
    // SAFETY: see above
    unsafe {
        (*p).avail_weapons = [0; 10];

        for i in 0..MAXWEAPONS {
            let weapon = (*p).weapons[i];

            if !weapon.owned {
                continue;
            }

            SYS_ASSERT!(!weapon.info.is_null());

            let key = (*weapon.info).bind_key;

            // update the status bar icons
            if (0..=9).contains(&key) {
                (*p).avail_weapons[key as usize] = 1;
            }
        }
    }
}

/// # Safety
///
/// The player must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_UpdateTotalArmour(p: *mut player_t) {
    // SAFETY: see above
    unsafe {
        (*p).totalarmour = 0.0;

        for i in 0..NUMARMOUR {
            (*p).totalarmour += (*p).armours[i];

            // forget the association once fully depleted
            if (*p).armours[i] <= 0.0 {
                (*p).armour_types[i] = ptr::null();
            }
        }

        if (*p).totalarmour > 999.0 {
            (*p).totalarmour = 999.0;
        }
    }
}

/// The name of a weapon, for messages.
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

/// Returns true if player did not already have the weapon.
/// If successful and 'index' is non-NULL, the new index is
/// stored there.
///
/// # Safety
///
/// The player and the definition must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_AddWeapon(
    player: *mut player_t,
    info: *mut weapondef_c,
    index: *mut c_int,
) -> bool {
    // SAFETY: see above
    unsafe {
        let mut slot = None;
        let mut upgrade_slot = None;

        // cannot own weapons if sprites are missing
        if !P_CheckWeaponSprite(info) {
            return false;
        }

        for i in 0..MAXWEAPONS {
            let weapon = (*player).weapons[i];
            let cur_info = weapon.info;

            // skip weapons that are being removed
            if weapon.flags & PLWEP_Removing != 0 {
                continue;
            }

            // find free slot
            if !weapon.owned {
                if slot.is_none() {
                    slot = Some(i);
                }
                continue;
            }

            // check if already own this weapon
            if cur_info == info {
                return false;
            }

            // don't downgrade any UPGRADED weapons
            if DDF_WeaponIsUpgrade(cur_info, info) {
                return false;
            }

            // check for weapon upgrades
            if cur_info == (*info).upgrade_weap {
                upgrade_slot = Some(i);
            }
        }

        let Some(slot) = slot else {
            return false;
        };

        if !index.is_null() {
            *index = slot as c_int;
        }

        debug!("P_AddWeapon: [{}] @ {slot}", weapon_name(info));

        (*player).weapons[slot] = playerweapon_t {
            info,
            owned: true,
            flags: 0,
            clip_size: [0, 0],
            model_skin: (*info).model_skin,
        };

        P_UpdateAvailWeapons(player);

        // for NoAmmo+Clip weapons, always begin with a full clip
        for ATK in 0..2 {
            if (*info).clip_size[ATK] > 0 && (*info).ammo[ATK] == AM_NoAmmo {
                (*player).weapons[slot].clip_size[ATK] = (*info).clip_size[ATK];
            }
        }

        // initial weapons should get a full clip
        if (*info).autogive {
            P_TryFillNewWeapon(player, slot as c_int, AM_DontCare, ptr::null_mut());
        }

        if let Some(upgrade_slot) = upgrade_slot {
            let old = upgrade_slot as c_int;

            (*player).weapons[upgrade_slot].owned = false;

            // check and update key_choices[]
            replace_key_choices(player, old, slot as c_int);

            // handle the case of holding the weapon which is being upgraded
            // by the new one.  We mark the old weapon for removal.

            if (*player).ready_wp == old {
                (*player).weapons[upgrade_slot].flags |= PLWEP_Removing;
                (*player).pending_wp = slot as c_int;
            } else {
                (*player).weapons[upgrade_slot].info = ptr::null_mut();
            }

            if (*player).pending_wp == old {
                (*player).pending_wp = slot as c_int;
            }
        }

        true
    }
}

/// Changes the keys which select this weapon.
unsafe fn replace_key_choices(player: *mut player_t, old: c_int, new: c_int) {
    // SAFETY: see above
    unsafe {
        for w in 0..=9 {
            if (*player).key_choices[w] == old {
                (*player).key_choices[w] = new;
            }
        }
    }
}

/// returns true if player had the weapon.
///
/// # Safety
///
/// The player and the definition must exist, and the player must have an object.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RemoveWeapon(player: *mut player_t, info: *mut weapondef_c) -> bool {
    // SAFETY: see above
    unsafe {
        // Note: no need to check PLWEP_Removing
        let Some(slot) = owned_weapon(player, info) else {
            return false;
        };

        debug!("P_RemoveWeapon: [{}] @ {slot}", weapon_name(info));

        let weapon = &raw mut (*player).weapons[slot];
        let slot = slot as c_int;

        (*weapon).owned = false;

        P_UpdateAvailWeapons(player);

        // fix the key choices
        replace_key_choices(player, slot, WPSEL_None);

        // handle the case of already holding the weapon.  We mark the
        // weapon as being removed (the flag is cleared once lowered).

        if (*player).ready_wp == slot {
            (*weapon).flags |= PLWEP_Removing;

            if (*player).pending_wp == WPSEL_NoChange {
                P_DropWeapon(player);
            }
        } else {
            (*weapon).info = ptr::null_mut();
        }

        if (*player).pending_wp == slot {
            P_SelectNewWeapon(player, -100, AM_DontCare);
        }

        SYS_ASSERT!((*player).pending_wp != slot);

        true
    }
}

/// Give the player the initial benefits when they start a game
/// (or restart after dying).  Sets up: ammo, ammo-limits, health,
/// armour, keys and weapons.
///
/// # Safety
///
/// The player and the definition must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_GiveInitialBenefits(p: *mut player_t, info: *const mobjtype_c) {
    // SAFETY: see above
    unsafe {
        (*p).ready_wp = WPSEL_None;
        (*p).pending_wp = WPSEL_NoChange;

        (*p).key_choices = [WPSEL_None; 10];

        // clear out ammo & ammo-limits
        (*p).ammo = [playerammo_t { num: 0, max: 0 }; NUMAMMO];

        // set health and armour
        (*p).health = (*info).spawnhealth;
        (*p).air_in_lungs = (*info).lung_capacity;
        (*p).underwater = false;

        (*p).armours = [0.0; NUMARMOUR];
        (*p).armour_types = [ptr::null(); NUMARMOUR];

        (*p).totalarmour = 0.0;
        (*p).cards = KF_NONE;

        // give all initial benefits
        P_GiveBenefitList(p, ptr::null_mut(), (*info).initial_benefits, false);

        // give all free weapons.  Needs to be after ammo, so that
        // clip weapons can get their clips filled.
        for i in 0..bridge_weapondef_count() {
            let w = bridge_weapondef(i);

            if (*w).autogive {
                P_AddWeapon(p, w, ptr::null_mut());
            }
        }

        // refresh to remove all stuff from status bar
        P_UpdateAvailWeapons(p);
    }
}
