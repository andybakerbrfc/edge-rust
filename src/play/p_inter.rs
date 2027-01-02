//! EDGE Interactions (picking up items etc..) Code
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_inter.cc`.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::ffi::{CStr, c_char, c_int};
use std::ptr;

use log::debug;

use crate::bridge::I_Error;
use crate::m_math::{M_Cos, M_Sin};
use crate::play::SYS_ASSERT;
use crate::play::constants::{
    CF_GODMODE, EF_SIMPLEARMOUR, PST_DEAD, S_NULL, SNCAT_Opponent, SNCAT_Player, TICRATE, VISIBLE,
    sk_baby, sk_nightmare,
};
use crate::play::cpp::{
    AM_Stop, CON_PlayerMessage, E_ClearInput, S_StartFX, automapactive,
    bridge_language, consoleplayer, deathmatch, gameskill, level_flags, numplayers, players,
    states,
};
use crate::play::ddf::attack::AF_Vampire;
use crate::play::ddf::thing::{
    AM_NoAmmo, ARMOUR_Blue, ARMOUR_Green, ARMOUR_Purple, ARMOUR_Red, ARMOUR_Yellow, BENEFIT_Ammo,
    BENEFIT_AmmoLimit, BENEFIT_Armour, BENEFIT_Health, BENEFIT_Key, BENEFIT_Powerup,
    BENEFIT_Weapon, EF_BOUNCE, EF_CLIMBABLE, EF_NEVERTARGET, EF_NOGRAVKILL, EF_NOGRUDGE, EF_USABLE,
    HF_FORCEPICKUP, HF_INVULNERABLE, HF_ULTRALOYAL, HF_VAMPIRE, MF_CORPSE, MF_COUNTITEM,
    MF_COUNTKILL, MF_DROPOFF, MF_DROPPED, MF_FLOAT, MF_JUSTHIT, MF_NOCLIP, MF_NOGRAVITY,
    MF_SHOOTABLE, MF_SKULLFLY, MF_SOLID, MF_SPECIAL, MF_STEALTH, MF_TOUCHY, PUFX_KeepPowerup,
    PUFX_PowerupEffect, PUFX_ScreenEffect, PUFX_SwitchWeapon, PW_Invulnerable, PW_Scuba, benefit_t,
    damage_c, label_offset_c, pickup_effect_c,
};
use crate::play::e_player::{NUMAMMO, NUMARMOUR, player_t};
use crate::play::p_local::{BASETHRESHOLD, DEATHVIEWHEIGHT};
use crate::play::p_maputl::P_ApproxSlope;
use crate::play::p_mobj::{
    MO_MIDZ, P_MobjCreateObject, P_MobjFindLabel, P_SetMobjStateDeferred, mobj_t,
};
use crate::play::p_user::{P_AddWeapon, P_PlayerSwitchWeapon, P_RemoveWeapon, P_UpdateTotalArmour};
use crate::play::p_weapon::{P_DropWeapon, P_TryFillNewWeapon, P_TrySwitchNewWeapon};
use crate::play::r_misc::R_PointToAngle;
use crate::play::rad_trig::RAD_MonsterIsDead;
use crate::random::{P_Random, P_RandomTest};

const BONUS_ADD: c_int = 6;
const BONUS_LIMIT: c_int = 100;

const DAMAGE_ADD_MIN: f32 = 3.0;
const DAMAGE_LIMIT: c_int = 100;

#[unsafe(no_mangle)]
pub static mut var_obituaries: bool = true;

struct pickup_info_t {
    /// full list of benefits
    list: *const benefit_t,
    /// lose stuff if true
    lose_em: bool,

    /// player picking it up
    player: *mut player_t,
    /// object to pick up
    special: *mut mobj_t,
    /// object was dropped by a monster
    dropped: bool,

    /// index (for player) of a new weapon, -1 = none
    new_weap: c_int,
    /// ammotype of new ammo, -1 = none
    new_ammo: c_int,

    /// player actually got the benefit
    got_it: bool,
    /// don't remove the thing from map
    keep_it: bool,
    /// don't make sound/flash/effects
    silent: bool,
    /// skip ammo
    no_ammo: bool,
}

// All unsafe functions below have the same condition, unless they say more.
//
// # Safety
//
// The level must be loaded, and all pointers must be valid.  A player who picks
// something up must have an object.

/// The benefits of a list, in order.
unsafe fn benefits(list: *const benefit_t) -> impl Iterator<Item = benefit_t> {
    // SAFETY: see above
    let get = |benefit: *const benefit_t| unsafe { benefit.as_ref().copied() };
    std::iter::successors(get(list), move |benefit| get(benefit.next))
}

unsafe fn P_CheckForBenefit(list: *const benefit_t, kind: c_int) -> bool {
    // SAFETY: see above
    unsafe { benefits(list).any(|be| be.r#type == kind) }
}

/// A macro in `cpp/epi/macros.h`.
fn I_ROUND(x: f32) -> c_int {
    (if x < 0.0 { x - 0.5 } else { x + 0.5 }) as c_int
}

/// Returns false if the ammo can't be picked up at all
///
/// -ACB- 1998/06/19 DDF Change: Number passed is the exact amount of ammo given.
/// -KM- 1998/11/25 Handles weapon change from priority.
unsafe fn GiveAmmo(pu: &mut pickup_info_t, be: &benefit_t) {
    if pu.no_ammo {
        return;
    }

    // SAFETY: see above
    unsafe {
        let ammo = be.sub.r#type;
        let mut num = I_ROUND(be.amount);

        // -AJA- in old deathmatch, weapons give 2.5 times more ammo
        if deathmatch == 1
            && P_CheckForBenefit(pu.list, BENEFIT_Weapon)
            && !pu.special.is_null()
            && !pu.dropped
        {
            // a double in C++, and the amount is not negative
            num = (f64::from(be.amount) * 2.5 + 0.5) as c_int;
        }

        if ammo == AM_NoAmmo || num <= 0 {
            return;
        }

        if !(0..NUMAMMO as c_int).contains(&ammo) {
            I_Error(&format!("GiveAmmo: bad type {ammo}"));
        }

        let player = pu.player;
        let stock = &raw mut (*player).ammo[ammo as usize];

        if pu.lose_em {
            if (*stock).num == 0 {
                return;
            }

            (*stock).num = ((*stock).num - num).max(0);

            pu.got_it = true;
            return;
        }

        // In Nightmare you need the extra ammo, in "baby" you are given double
        if !pu.special.is_null() && (gameskill == sk_baby || gameskill == sk_nightmare) {
            num <<= 1;
        }

        let mut did_pickup = false;

        // for newly acquired weapons (in the same benefit list) which have
        // a clip, try to "bundle" this ammo inside that clip.
        if pu.new_weap >= 0 {
            did_pickup = P_TryFillNewWeapon(player, pu.new_weap, ammo, &mut num);

            if num == 0 {
                pu.got_it = true;
                return;
            }
        }

        // divide by two _here_, which means that the ammo for filling
        // clip weapons is not affected by the MF_DROPPED flag.
        if num > 1 && pu.dropped {
            num /= 2;
        }

        if (*stock).num == (*stock).max {
            if did_pickup {
                pu.got_it = true;
            }
            return;
        }

        // if there is some fresh ammo, we should change weapons
        if (*stock).num == 0 {
            pu.new_ammo = ammo;
        }

        (*stock).num = ((*stock).num + num).min((*stock).max);

        pu.got_it = true;
    }
}

unsafe fn GiveAmmoLimit(pu: &mut pickup_info_t, be: &benefit_t) {
    // SAFETY: see above
    unsafe {
        let ammo = be.sub.r#type;
        let limit = I_ROUND(be.amount);

        if ammo == AM_NoAmmo {
            return;
        }

        if !(0..NUMAMMO as c_int).contains(&ammo) {
            I_Error(&format!("GiveAmmoLimit: bad type {ammo}"));
        }

        let stock = &raw mut (*pu.player).ammo[ammo as usize];

        if (!pu.lose_em && limit < (*stock).max) || (pu.lose_em && limit > (*stock).max) {
            return;
        }

        (*stock).max = limit;

        // new limit could be lower...
        if (*stock).num > (*stock).max {
            (*stock).num = (*stock).max;
        }

        pu.got_it = true;
    }
}

/// The weapon thing may have a MF_DROPPED flag or'ed in.
///
/// -AJA- 2000/03/02: Reworked for new benefit_t stuff.
unsafe fn GiveWeapon(pu: &mut pickup_info_t, be: &benefit_t) {
    // SAFETY: see above
    unsafe {
        let info = be.sub.weap;
        let mut pw_index = 0;

        SYS_ASSERT!(!info.is_null());

        if pu.lose_em {
            if P_RemoveWeapon(pu.player, info) {
                pu.got_it = true;
            }
            return;
        }

        // special handling for CO-OP and OLD DeathMatch
        if numplayers > 1 && deathmatch != 2 && !pu.special.is_null() && !pu.dropped {
            if !P_AddWeapon(pu.player, info, &mut pw_index) {
                pu.no_ammo = true;
                return;
            }

            pu.new_weap = pw_index;
            pu.keep_it = true;
            pu.got_it = true;
            return;
        }

        if !P_AddWeapon(pu.player, info, &mut pw_index) {
            return;
        }

        pu.new_weap = pw_index;
        pu.got_it = true;
    }
}

/// Returns false if not health is not needed,
///
/// New Procedure: -ACB- 1998/06/21
unsafe fn GiveHealth(pu: &mut pickup_info_t, be: &benefit_t) {
    // SAFETY: see above
    unsafe {
        let player = pu.player;

        if pu.lose_em {
            P_DamageMobj(
                (*player).mo,
                pu.special,
                ptr::null_mut(),
                be.amount,
                ptr::null(),
                false,
            );
            pu.got_it = true;
            return;
        }

        if (*player).health >= be.limit {
            return;
        }

        (*player).health += be.amount;

        if (*player).health > be.limit {
            (*player).health = be.limit;
        }

        (*(*player).mo).health = (*player).health;

        pu.got_it = true;
    }
}

/// Returns false if the new armour would not benefit
unsafe fn GiveArmour(pu: &mut pickup_info_t, be: &benefit_t) {
    // SAFETY: see above
    unsafe {
        let a_class = be.sub.r#type;

        SYS_ASSERT!(0 <= a_class && a_class < NUMARMOUR as c_int);
        let a_class = a_class as usize;

        let player = pu.player;
        let armours = &raw mut (*player).armours;

        if pu.lose_em {
            if (*armours)[a_class] == 0.0 {
                return;
            }

            (*armours)[a_class] -= be.amount;
            if (*armours)[a_class] < 0.0 {
                (*armours)[a_class] = 0.0;
            }

            P_UpdateTotalArmour(player);

            pu.got_it = true;
            return;
        }

        let mut amount = be.amount;
        let mut upgrade: f32 = 0.0;

        if pu.special.is_null() || (*pu.special).extendedflags & EF_SIMPLEARMOUR != 0 {
            let slack = be.limit - (*armours)[a_class];

            if amount > slack {
                amount = slack;
            }

            if amount <= 0.0 {
                return;
            }
        } else {
            /* Doom emulation */
            let mut slack = be.limit - (*player).totalarmour;

            if slack < 0.0 {
                return;
            }

            // we try to Upgrade any lower class armour with this armour.
            for cl in (0..a_class).rev() {
                upgrade += (*armours)[cl];
            }

            // cannot upgrade more than the specified amount
            if upgrade > amount {
                upgrade = amount;
            }

            slack += upgrade;

            if amount > slack {
                amount = slack;
            }

            SYS_ASSERT!(amount >= 0.0);
            SYS_ASSERT!(upgrade >= 0.0);

            if amount == 0.0 && upgrade == 0.0 {
                return;
            }
        }

        (*armours)[a_class] += amount;

        // -AJA- 2007/08/22: armor associations
        if !pu.special.is_null() && (*(*pu.special).info).armour_protect >= 0.0 {
            (*player).armour_types[a_class] = (*pu.special).info;
        }

        for cl in (0..a_class).rev() {
            if upgrade <= 0.0 {
                break;
            }

            if (*armours)[cl] >= upgrade {
                (*armours)[cl] -= upgrade;
                break;
            } else if (*armours)[cl] > 0.0 {
                upgrade -= (*armours)[cl];
                (*armours)[cl] = 0.0;
            }
        }

        P_UpdateTotalArmour(player);

        pu.got_it = true;
    }
}

unsafe fn GiveKey(pu: &mut pickup_info_t, be: &benefit_t) {
    // SAFETY: see above
    unsafe {
        let key = be.sub.r#type;
        let player = pu.player;

        if pu.lose_em {
            if (*player).cards & key == 0 {
                return;
            }

            (*player).cards &= !key;
        } else {
            if (*player).cards & key != 0 {
                return;
            }

            (*player).cards |= key;
        }

        // -AJA- leave keys in Co-op games
        if deathmatch == 0 && numplayers > 1 {
            pu.keep_it = true;
        }

        pu.got_it = true;
    }
}

/// DDF Change: duration is now passed as a parameter, for the berserker
///             the value is the health given, extendedflags also passed.
///
/// The code was changes to a switch instead of a series of if's, also
/// included is the use of limit, which gives a maxmium amount of protection
/// for this item. -ACB- 1998/06/20
unsafe fn GivePower(pu: &mut pickup_info_t, be: &benefit_t) {
    // -ACB- 1998/06/20 - calculate duration in seconds
    let duration = be.amount * TICRATE as f32;
    let limit = be.limit * TICRATE as f32;

    // SAFETY: see above
    unsafe {
        let player = pu.player;
        let kind = be.sub.r#type;
        let power = &raw mut (*player).powers[kind as usize];

        if pu.lose_em {
            if *power == 0.0 {
                return;
            }

            *power -= duration;

            if *power < 0.0 {
                *power = 0.0;
            }

            pu.got_it = true;
            return;
        }

        if *power >= limit {
            return;
        }

        *power += duration;

        if *power > limit {
            *power = limit;
        }

        // special handling for scuba...
        if kind == PW_Scuba {
            (*player).air_in_lungs = (*(*(*player).mo).info).lung_capacity;
        }

        pu.got_it = true;
    }
}

unsafe fn DoGiveBenefitList(pu: &mut pickup_info_t) {
    // SAFETY: see above
    unsafe {
        // handle weapons first, since this affects ammo handling

        for be in benefits(pu.list) {
            if be.r#type == BENEFIT_Weapon && be.amount >= 0.0 {
                GiveWeapon(pu, &be);
            }
        }

        for be in benefits(pu.list) {
            // Put the checking in for neg amounts at benefit level. Powerups can be neg
            // if they last all level. -ACB- 2004/02/04

            if be.r#type == BENEFIT_Powerup {
                GivePower(pu, &be);
            } else if be.amount >= 0.0 {
                match be.r#type {
                    BENEFIT_Ammo => GiveAmmo(pu, &be),
                    BENEFIT_AmmoLimit => GiveAmmoLimit(pu, &be),
                    BENEFIT_Key => GiveKey(pu, &be),
                    BENEFIT_Health => GiveHealth(pu, &be),
                    BENEFIT_Armour => GiveArmour(pu, &be),
                    _ => {}
                }
            }
        }
    }
}

/// Give all the benefits in the list to the player.  `special' is the
/// special object that all these benefits came from, or NULL if they
/// came from the initial_benefits list.  When `lose_em' is true, the
/// benefits should be taken away instead.  Returns true if _any_
/// benefit was picked up (or lost), or false if none of them were.
///
/// # Safety
///
/// The player must have an object, and the list must be valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_GiveBenefitList(
    player: *mut player_t,
    special: *mut mobj_t,
    list: *const benefit_t,
    lose_em: bool,
) -> bool {
    let mut info = pickup_info_t {
        list,
        lose_em,

        player,
        special,
        dropped: false,

        new_weap: -1,
        new_ammo: -1,

        got_it: false,
        keep_it: false,
        silent: false,
        no_ammo: false,
    };

    // SAFETY: see above
    unsafe { DoGiveBenefitList(&mut info) };

    info.got_it
}

unsafe fn RunPickupEffects(player: *mut player_t, list: *const pickup_effect_c) {
    let mut list = list;

    // SAFETY: see above
    unsafe {
        while !list.is_null() {
            match (*list).r#type {
                PUFX_SwitchWeapon => {
                    P_PlayerSwitchWeapon(player, (*list).sub.weap);
                }

                PUFX_KeepPowerup => (*player).keep_powers |= 1 << (*list).sub.r#type,

                PUFX_PowerupEffect => {
                    // FIXME
                }

                PUFX_ScreenEffect => {
                    // FIXME
                }

                _ => {}
            }
            list = (*list).next;
        }
    }
}

/// -KM- 1999/01/31 Things that give you item bonus are always
///  picked up.  Picked up object is set to death frame instead
///  of removed so that effects can happen.
///
/// # Safety
///
/// The level must be loaded, and both objects must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_TouchSpecialThing(special: *mut mobj_t, toucher: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let delta = (*special).z - (*toucher).z;

        // out of reach
        if delta > (*toucher).height || delta < -(*special).height {
            return;
        }

        if (*toucher).player.is_null() {
            return;
        }

        // Dead thing touching. Can happen with a sliding player corpse.
        if (*toucher).health <= 0.0 {
            return;
        }

        // -KM- 1998/09/27 Sounds.ddf
        let sound = (*(*special).info).activesound;

        let player = (*toucher).player;

        // First handle lost benefits
        let mut info = pickup_info_t {
            list: (*(*special).info).lose_benefits,
            lose_em: true,

            player,
            special,
            dropped: (*special).flags & MF_DROPPED != 0,

            new_weap: -1, // the most recently added weapon (must be new)
            new_ammo: -1, // got fresh ammo (old count was zero).

            got_it: false,
            keep_it: false,
            silent: false,
            no_ammo: false,
        };
        DoGiveBenefitList(&mut info);

        // Run through the list of all pickup benefits...
        info.list = (*(*special).info).pickup_benefits;
        info.lose_em = false;
        DoGiveBenefitList(&mut info);

        if (*special).flags & MF_COUNTITEM != 0 {
            (*player).itemcount += 1;
            info.got_it = true;
        } else if (*special).hyperflags & HF_FORCEPICKUP != 0 {
            info.got_it = true;
            info.keep_it = false;
        }

        if !info.got_it {
            return;
        }

        if !info.keep_it {
            (*special).health = 0.0;
            P_KillMobj((*player).mo, special, ptr::null(), false);
        }

        // do all the special effects, lights & sound etc...
        if !info.silent {
            (*player).bonuscount = ((*player).bonuscount + BONUS_ADD).min(BONUS_LIMIT);

            let message = (*(*special).info).pickup_message;
            if !message.is_null() {
                let message = bridge_language(message);
                if !message.is_null() {
                    CON_PlayerMessage((*player).pnum, c"%s".as_ptr(), message);
                }
            }

            if !sound.is_null() {
                let sfx_cat = if player == players[consoleplayer as usize] {
                    SNCAT_Player
                } else {
                    SNCAT_Opponent
                };

                S_StartFX(sound, sfx_cat, (*player).mo.cast(), 0);
            }

            if info.new_weap >= 0 || info.new_ammo >= 0 {
                P_TrySwitchNewWeapon(player, info.new_weap, info.new_ammo);
            }
        }

        RunPickupEffects(player, (*(*special).info).pickup_effects);
    }
}

/// Replaces `%` and a letter with the text for this letter.
///
/// FIXME: move this into utility code
fn PatternSubst(format: &[u8], keywords: &[(u8, &str)]) -> Vec<u8> {
    let mut result = Vec::new();
    let mut format = format;

    while let Some(pos) = format.iter().position(|&c| c == b'%') {
        result.extend_from_slice(&format[..pos]);

        let Some(&key) = format.get(pos + 1) else {
            return result;
        };

        if key.is_ascii_alphabetic() {
            if let Some((_, text)) = keywords.iter().find(|(keyword, _)| *keyword == key) {
                result.extend_from_slice(text.as_bytes());
            }
        } else if key == b'%' {
            result.push(b'%');
        } else {
            result.extend_from_slice(&[b'%', key]);
        }

        format = &format[pos + 2..];
    }

    result.extend_from_slice(format);
    result
}

unsafe fn DoObituary(format: &CStr, victim: *mut mobj_t) {
    let keywords = [(b'o', "the player"), (b'k', "a foe")];

    let mut msg = PatternSubst(format.to_bytes(), &keywords);
    msg.push(0);

    // SAFETY: see above
    unsafe {
        let pnum = (*(*victim).player).pnum;
        CON_PlayerMessage(pnum, c"%s".as_ptr(), msg.as_ptr().cast::<c_char>());
    }
}

unsafe fn P_ObituaryMessage(victim: *mut mobj_t, killer: *mut mobj_t, damtype: *const damage_c) {
    // SAFETY: see above
    unsafe {
        if !var_obituaries {
            return;
        }

        if !damtype.is_null() {
            let r#ref = (*damtype).obituary.data;

            if !r#ref.is_null() && *r#ref != 0 {
                let format = bridge_language(r#ref);
                if !format.is_null() {
                    DoObituary(CStr::from_ptr(format), victim);
                    return;
                }

                let name = CStr::from_ptr(r#ref).to_string_lossy();
                debug!("Missing obituary entry in LDF: '{name}'");
            }
        }

        if !killer.is_null() {
            DoObituary(c"%o was killed.", victim);
        } else {
            DoObituary(c"%o died.", victim);
        }
    }
}

/// The state with the label of a damage type.  `S_NULL` if it has no label, or
/// the object has no such state.
unsafe fn labelled_state(target: *mut mobj_t, label: &label_offset_c) -> c_int {
    if label.label.data.is_null() {
        return S_NULL;
    }
    // SAFETY: see above
    let state = unsafe { P_MobjFindLabel(target, label.label.data) };
    if state != S_NULL {
        state + label.offset
    } else {
        S_NULL
    }
}

/// Altered to reflect the fact that the dropped item is a pointer to
/// mobjtype_c, uses new procedure: P_MobjCreateObject.
///
/// Note: Damtype can be NULL here.
///
/// -ACB- 1998/08/01
///
/// -AJA- 1999/09/12: Now uses P_SetMobjStateDeferred, since this
///       routine can be called by TryMove/PIT_CheckRelThing/etc.
///
/// # Safety
///
/// The level must be loaded, and the target must exist.  `source` and `damtype`
/// can be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_KillMobj(
    source: *mut mobj_t,
    target: *mut mobj_t,
    damtype: *const damage_c,
    weak_spot: bool,
) {
    // SAFETY: see above
    unsafe {
        // -AJA- 2006/09/10: Voodoo doll handling for coop
        if !(*target).player.is_null() && (*(*target).player).mo != target {
            P_KillMobj(source, (*(*target).player).mo, damtype, weak_spot);
            (*target).player = ptr::null_mut();
        }

        (*target).flags &= !(MF_SPECIAL | MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY | MF_TOUCHY);
        (*target).extendedflags &= !(EF_BOUNCE | EF_USABLE | EF_CLIMBABLE);

        if (*target).extendedflags & EF_NOGRAVKILL == 0 {
            (*target).flags &= !MF_NOGRAVITY;
        }

        (*target).flags |= MF_CORPSE | MF_DROPOFF;
        (*target).height /= 4.0;

        RAD_MonsterIsDead(target);

        let player = (*target).player;

        if !source.is_null() && !(*source).player.is_null() {
            let killer = (*source).player;

            // count for intermission
            if (*target).flags & MF_COUNTKILL != 0 {
                (*killer).killcount += 1;
            }

            if !player.is_null() {
                // Killed a team mate?
                if (*target).side & (*source).side != 0 {
                    (*killer).frags -= 1;
                    (*killer).totalfrags -= 1;
                } else {
                    (*killer).frags += 1;
                    (*killer).totalfrags += 1;
                }
            }
        } else if deathmatch == 0 && numplayers <= 1 && (*target).flags & MF_COUNTKILL != 0 {
            // count all monster deaths,
            // even those caused by other monsters
            (*players[consoleplayer as usize]).killcount += 1;
        }

        if !player.is_null() {
            P_ObituaryMessage(target, source, damtype);

            // count environment kills against you
            if source.is_null() {
                (*player).frags -= 1;
                (*player).totalfrags -= 1;
            }

            (*target).flags &= !MF_SOLID;
            (*player).playerstate = PST_DEAD;
            (*player).std_viewheight = DEATHVIEWHEIGHT.min((*target).height / 3.0);
            (*player).actual_speed = 0.0;

            P_DropWeapon(player);

            let is_console = player == players[consoleplayer as usize];

            // don't die in auto map, switch view prior to dying
            if is_console && automapactive {
                AM_Stop();
            }

            // don't immediately restart when USE key was pressed
            if is_console {
                E_ClearInput();
            }
        }

        let info = (*target).info;

        let mut state = S_NULL;
        let mut overkill = (*target).health < -(*info).spawnhealth;

        if weak_spot {
            state = P_MobjFindLabel(target, c"WEAKDEATH".as_ptr());
            if state == S_NULL {
                overkill = true;
            }
        }

        if state == S_NULL && overkill && !damtype.is_null() {
            state = labelled_state(target, &(*damtype).overkill);
        }

        if state == S_NULL && overkill && (*info).overkill_state != 0 {
            state = (*info).overkill_state;
        }

        if state == S_NULL && !damtype.is_null() {
            state = labelled_state(target, &(*damtype).death);
        }

        if state == S_NULL {
            state = (*info).death_state;
        }

        P_SetMobjStateDeferred(target, state, P_Random() & 3);

        // Drop stuff. This determines the kind of object spawned
        // during the death frame of a thing.
        let item = (*(*target).info).dropitem;
        if !item.is_null() {
            let mo = P_MobjCreateObject((*target).x, (*target).y, (*target).floorz, item);

            // -ES- 1998/07/18 NULL check to prevent crashing
            if !mo.is_null() {
                (*mo).flags |= MF_DROPPED;
            }
        }
    }
}

/// Like P_DamageMobj, but only pushes the target object around
/// (doesn't inflict any damage).  Parameters are:
///
/// * target    - mobj to be thrust.
/// * inflictor - mobj causing the thrusting.
/// * thrust    - amount of thrust done (same values as damage).  Can
///               be negative to "pull" instead of push.
///
/// -AJA- 1999/11/06: Wrote this routine.
///
/// # Safety
///
/// Both objects must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ThrustMobj(target: *mut mobj_t, inflictor: *mut mobj_t, thrust: f32) {
    // SAFETY: see above
    unsafe {
        // check for immunity against the attack
        if (*target).hyperflags & HF_INVULNERABLE != 0 {
            return;
        }

        let info = (*target).info;

        if attack_class(inflictor).is_some_and(|class| class & !(*info).immunity == 0) {
            return;
        }

        let dx = (*target).x - (*inflictor).x;
        let dy = (*target).y - (*inflictor).y;

        // don't thrust if at the same location (no angle)
        if dx.abs() < 1.0 && dy.abs() < 1.0 {
            return;
        }

        let angle = R_PointToAngle(0.0, 0.0, dx, dy);

        // -ACB- 2000/03/11 Div-by-zero check...
        SYS_ASSERT!((*info).mass != 0.0);

        let mut push = 12.0 * thrust / (*info).mass;

        // limit thrust to reasonable values
        if push < -40.0 {
            push = -40.0;
        }
        if push > 40.0 {
            push = 40.0;
        }

        (*target).mom.x += push * M_Cos(angle);
        (*target).mom.y += push * M_Sin(angle);

        if level_flags.true3dgameplay {
            let dz = MO_MIDZ(target) - MO_MIDZ(inflictor);
            let slope = P_ApproxSlope(dx, dy, dz);

            (*target).mom.z += push * slope / 2.0;
        }
    }
}

/// The attack class of the attack which `inflictor` does.  `None` if there is no
/// inflictor or no attack.
unsafe fn attack_class(inflictor: *const mobj_t) -> Option<c_int> {
    // SAFETY: see above
    unsafe {
        let attack = inflictor.as_ref()?.currentattack;
        attack.as_ref().map(|attack| attack.attack_class)
    }
}

/// Damages both enemies and players, decreases the amount of health
/// an mobj has and "kills" an mobj in the event of health being 0 or
/// less, the parameters are:
///
/// * Target    - mobj to be damaged.
/// * Inflictor - mobj which is causing the damage.
/// * Source    - mobj who is responsible for doing the damage. Can be NULL
/// * Amount    - amount of damage done.
/// * Damtype   - type of damage (for override states).  Can be NULL
///
/// Both source and inflictor can be NULL, slime damage and barrel
/// explosions etc....
///
/// -AJA- 1999/09/12: Now uses P_SetMobjStateDeferred, since this
///       routine can be called by TryMove/PIT_CheckRelThing/etc.
///
/// # Safety
///
/// The level must be loaded, and the target must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_DamageMobj(
    target: *mut mobj_t,
    inflictor: *mut mobj_t,
    source: *mut mobj_t,
    damage: f32,
    damtype: *const damage_c,
    weak_spot: bool,
) {
    let mut damage = damage;

    // SAFETY: see above
    unsafe {
        if (*target).flags & MF_SHOOTABLE == 0 {
            return;
        }

        if (*target).health <= 0.0 {
            return;
        }

        // check for immunity against the attack
        if (*target).hyperflags & HF_INVULNERABLE != 0 {
            return;
        }

        let info = (*target).info;
        let class = attack_class(inflictor);

        // Is the class of the attack part of these bits?
        let only_in = |bits: c_int| class.is_some_and(|class| class & !bits == 0);

        if !weak_spot && only_in((*info).immunity) {
            return;
        }

        // check for partial resistance against the attack
        if !weak_spot && damage >= 0.1 && only_in((*info).resistance) {
            damage = (damage * (*info).resist_multiply).max(0.1);
        }

        // -ACB- 1998/07/12 Use Visibility Enum
        // A Damaged Stealth Creature becomes more visible
        if (*target).flags & MF_STEALTH != 0 {
            (*target).vis_target = VISIBLE;
        }

        stop_skull(target);

        let player = (*target).player;

        // Some close combat weapons should not
        // inflict thrust and push the victim out of reach,
        // thus kick away unless using the chainsaw.

        let no_thrust = || {
            let attacker = if source.is_null() {
                ptr::null_mut()
            } else {
                (*source).player
            };
            !attacker.is_null()
                && (*attacker).ready_wp >= 0
                && (*(*attacker).weapons[(*attacker).ready_wp as usize].info).nothrust
        };

        if !inflictor.is_null() && (*target).flags & MF_NOCLIP == 0 && !no_thrust() {
            // make fall forwards sometimes
            if damage < 40.0
                && damage > (*target).health
                && (*target).z - (*inflictor).z > 64.0
                && P_Random() & 1 != 0
            {
                P_ThrustMobj(target, inflictor, -damage * 4.0);
            } else {
                P_ThrustMobj(target, inflictor, damage);
            }
        }

        // player specific
        if !player.is_null() {
            // ignore damage in GOD mode, or with INVUL powerup
            if (*player).cheats & CF_GODMODE != 0
                || (*player).powers[PW_Invulnerable as usize] > 0.0
            {
                return;
            }

            // take half damage in trainer mode
            if gameskill == sk_baby {
                damage /= 2.0;
            }

            match armour_damage(player, damage, class, damtype) {
                Some(rest) => damage = rest,
                None => return, /* immune : we can go home early! */
            }

            P_UpdateTotalArmour(player);

            (*player).attacker = source;

            // add damage after armour / invuln detection
            if damage > 0.0 {
                (*player).damagecount += damage.max(DAMAGE_ADD_MIN) as c_int;
                (*player).damage_pain += damage;
            }

            // teleport stomp does 10k points...
            if (*player).damagecount > DAMAGE_LIMIT {
                (*player).damagecount = DAMAGE_LIMIT;
            }
        }

        // do the damage
        (*target).health -= damage;

        if !player.is_null() {
            // mirror mobj health here for Dave
            (*player).health = (*target).health.max(0.0);
        }

        // -AJA- 2007/11/06: vampire mode!
        if !source.is_null()
            && source != target
            && (*source).health < (*(*source).info).spawnhealth
            && ((*source).hyperflags & HF_VAMPIRE != 0
                || (class.is_some() && (*(*inflictor).currentattack).flags & AF_Vampire != 0))
        {
            let qty = (if !(*target).player.is_null() {
                0.5
            } else {
                0.25
            }) * damage;

            (*source).health = ((*source).health + qty).min((*(*source).info).spawnhealth);

            if !(*source).player.is_null() {
                (*(*source).player).health = (*source).health;
            }
        }

        if (*target).health <= 0.0 {
            P_KillMobj(source, target, damtype, weak_spot);
            return;
        }

        // enter pain states
        let pain_chance = if (*target).flags & MF_SKULLFLY != 0 {
            0.0
        } else if weak_spot && (*info).weak.painchance >= 0.0 {
            (*info).weak.painchance
        } else if (*info).resist_painchance >= 0.0 && only_in((*info).resistance) {
            (*info).resist_painchance
        } else {
            (*info).painchance
        };

        if pain_chance > 0.0 && P_RandomTest(pain_chance) {
            // setup to hit back
            (*target).flags |= MF_JUSTHIT;

            let mut state = S_NULL;

            if weak_spot {
                state = P_MobjFindLabel(target, c"WEAKPAIN".as_ptr());
            }

            if state == S_NULL && !damtype.is_null() {
                state = labelled_state(target, &(*damtype).pain);
            }

            if state == S_NULL {
                state = (*info).pain_state;
            }

            if state != S_NULL {
                P_SetMobjStateDeferred(target, state, 0);
            }
        }

        // we're awake now...
        (*target).reactiontime = 0;

        let ultra_loyal = !source.is_null()
            && (*target).hyperflags & HF_ULTRALOYAL != 0
            && (*source).side & (*target).side != 0;

        if ((*target).threshold == 0 || (*target).extendedflags & EF_NOGRUDGE != 0)
            && !source.is_null()
            && source != target
            && (*source).extendedflags & EF_NEVERTARGET == 0
            && !ultra_loyal
        {
            // if not intent on another player, chase after this one
            mobj_t::SetTarget(target, source);
            (*target).threshold = BASETHRESHOLD;

            if ptr::eq((*target).state, states.add((*info).idle_state as usize))
                && (*info).chase_state != 0
            {
                P_SetMobjStateDeferred(target, (*info).chase_state, 0);
            }
        }
    }
}

/// Lets the armour of a player take damage.  Returns the damage which is left, or
/// `None` if the player is immune.  Part of `P_DamageMobj`.
///
/// `class` is the class of the attack.
unsafe fn armour_damage(
    player: *mut player_t,
    damage: f32,
    class: Option<c_int>,
    damtype: *const damage_c,
) -> Option<f32> {
    let mut damage = damage;

    // SAFETY: see above
    unsafe {
        if !damtype.is_null() && (*damtype).no_armour {
            return Some(damage);
        }

        let armours = &raw mut (*player).armours;
        let has_class = |bits: c_int| class.is_none_or(|class| class & !bits == 0);

        // preliminary check: immunity and resistance
        for i in (0..NUMARMOUR).rev() {
            if (*armours)[i] <= 0.0 {
                continue;
            }

            let arm_info = (*player).armour_types[i];

            if arm_info.is_null() || class.is_none() {
                continue;
            }

            // this armor does not provide any protection for this attack
            if !has_class((*arm_info).armour_class) {
                continue;
            }

            if has_class((*arm_info).immunity) {
                return None;
            }

            if damage > 0.1 && has_class((*arm_info).resistance) {
                damage = (damage * (*arm_info).resist_multiply).max(0.1);
            }
        }

        // check which armour can take some damage
        for i in (0..NUMARMOUR).rev() {
            if (*armours)[i] <= 0.0 {
                continue;
            }

            let arm_info = (*player).armour_types[i];

            // this armor does not provide any protection for this attack
            if !arm_info.is_null() && !has_class((*arm_info).armour_class) {
                continue;
            }

            let mut saved = if !arm_info.is_null() {
                damage * (*arm_info).armour_protect
            } else {
                let part = match i as c_int {
                    ARMOUR_Green => 0.33,
                    ARMOUR_Blue => 0.50,
                    ARMOUR_Purple => 0.66,
                    ARMOUR_Yellow => 0.75,
                    ARMOUR_Red => 0.90,

                    _ => I_Error(&format!("INTERNAL ERROR in P_DamageMobj: bad armour {i}\n")),
                };
                (f64::from(damage) * part) as f32
            };

            if (*armours)[i] <= saved {
                // armour is used up
                saved = (*armours)[i];
            }

            damage -= saved;

            if !arm_info.is_null() {
                saved *= (*arm_info).armour_deplete;
            }

            (*armours)[i] -= saved;

            // don't apply inner armour unless outer is finished
            if (*armours)[i] > 0.0 {
                break;
            }

            (*armours)[i] = 0.0;
        }
    }

    Some(damage)
}

/// Stops a flying skull which is hit.
unsafe fn stop_skull(target: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        if (*target).flags & MF_SKULLFLY != 0 {
            (*target).mom.x = 0.0;
            (*target).mom.y = 0.0;
            (*target).mom.z = 0.0;
            (*target).flags &= !MF_SKULLFLY;
        }
    }
}

/// For killing monsters and players when something teleports on top
/// of them.  Even the invulnerability powerup doesn't stop it.  Also
/// used for the kill-all cheat.  Inflictor and damtype can be NULL.
///
/// # Safety
///
/// The level must be loaded, and the target must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_TelefragMobj(
    target: *mut mobj_t,
    inflictor: *mut mobj_t,
    damtype: *const damage_c,
) {
    // SAFETY: see above
    unsafe {
        if (*target).health <= 0.0 {
            return;
        }

        (*target).health = -1000.0;

        if (*target).flags & MF_STEALTH != 0 {
            (*target).vis_target = VISIBLE;
        }

        stop_skull(target);

        let player = (*target).player;
        if !player.is_null() {
            (*player).attacker = inflictor;
            (*player).damagecount = DAMAGE_LIMIT;
            (*player).damage_pain = (*(*target).info).spawnhealth;
        }

        P_KillMobj(inflictor, target, damtype, false);
    }
}
