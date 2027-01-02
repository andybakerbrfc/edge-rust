//! EDGE Radius Trigger Code: running the scripts
//!
//!  Copyright (c) 1999-2010  The EDGE Team.
//!  GPL version 2 or later.
//!
//! A translation of most of `cpp/src/rad_trig.cc`.  Menus are still there.
//!
//! -KM- 1998/11/25 Fixed problems created by DDF.
//!   Radius Triggers can be added to wad files.  RSCRIPT is the lump.
//!   Tip function can handle graphics.
//!   New functions: ondeath, #version
//!   Radius Triggers with radius < 0 affect entire map.
//!   Radius triggers used to save compatibility with hacks in Doom/Doom2
//!       (eg MAP07, E2M8, E3M8, MAP32 etc..)
//!
//! -AJA- 1999/10/23: Began work on a state model for RTS actions.
//!
//! -AJA- 1999/10/24: Split off actions into rad_act.c, and structures
//!       into the rad_main.h file.
//!
//! -AJA- 2000/01/04: Split off parsing code into rad_pars.c.

#![allow(non_snake_case, non_upper_case_globals)]

use std::ffi::{CStr, c_char, c_int};
use std::ptr;

use edge_parse::domain::{SourceText, same_name};
use log::warn;

use crate::bridge::I_Error;
use crate::c_text::show;
use crate::play::SYS_ASSERT;
use crate::play::constants::PST_DEAD;
use crate::play::cpp::{
    G_CheckConditions, G_CheckWhenAppear, RAD_ResetTips, S_StopFX, bridge_delete_trigger,
    bridge_mobjtype, bridge_mobjtype_by_number, bridge_new_trigger, numplayers, players,
    rts_menuactive,
};
use crate::play::ddf::thing::HF_WAIT_UNTIL_DEAD;
use crate::play::e_player::MAXPLAYERS;
use crate::play::p_mobj::{P_MobjFindLabel, P_SetMobjStateDeferred, mobj_t, mobjlisthead};
use crate::play::p_setup::{numsectors, sectors};
use crate::play::r_misc::R_PointInSubsector;
use crate::play::rad_defs::{
    REPEAT_FOREVER, rad_script_t, rad_trigger_t, rts_state_t, s_ondeath_t, s_onheight_t,
};
use crate::random::P_Random;

/// Static Scripts.  Never change once all scripts have been read in.
#[unsafe(no_mangle)]
pub static mut r_scripts: *mut rad_script_t = ptr::null_mut();

/// Dynamic Triggers.  These only exist for the current level.
#[unsafe(no_mangle)]
pub static mut active_triggers: *mut rad_trigger_t = ptr::null_mut();

// SAFETY, for this module: scripts are never freed.  Triggers are only used on the main
// thread, and stay in the list of active triggers until they are freed.

/// `DDF_CompareName(a, b) == 0`
///
/// # Safety
///
/// Both must be C strings.
pub unsafe fn is_same_name(a: *const c_char, b: *const c_char) -> bool {
    let decode = |text| SourceText::decode(unsafe { CStr::from_ptr(text) }.to_bytes());
    same_name(&decode(a), &decode(b))
}

/// For messages.
///
/// # Safety
///
/// It must be a C string.
pub unsafe fn name_of(text: *const c_char) -> String {
    show(unsafe { CStr::from_ptr(text) }.to_bytes())
}

unsafe fn RAD_FindScriptByName(map_name: *const c_char, name: *const c_char) -> *mut rad_script_t {
    unsafe {
        let mut scr = r_scripts;
        while !scr.is_null() {
            if !(*scr).script_name.is_null()
                && CStr::from_ptr((*scr).mapid) == CStr::from_ptr(map_name)
                && is_same_name((*scr).script_name, name)
            {
                return scr;
            }
            scr = (*scr).next;
        }
        I_Error(&format!(
            "RTS: No such script `{}' on map {}.\n",
            name_of(name),
            name_of(map_name)
        ))
    }
}

/// # Safety
///
/// `name` must be a C string.
pub unsafe fn RAD_FindTriggerByName(name: *const c_char) -> *mut rad_trigger_t {
    unsafe {
        let mut trig = active_triggers;
        while !trig.is_null() {
            let script_name = (*(*trig).info).script_name;
            if !script_name.is_null() && is_same_name(script_name, name) {
                return trig;
            }
            trig = (*trig).next;
        }
        warn!("RTS: No such trigger `{}'.", name_of(name));
        ptr::null_mut()
    }
}

unsafe fn RAD_FindTriggerByScript(scr: *const rad_script_t) -> *mut rad_trigger_t {
    unsafe {
        let mut trig = active_triggers;
        while !trig.is_null() {
            if ptr::eq((*trig).info, scr) {
                return trig;
            }
            trig = (*trig).next;
        }
        ptr::null_mut() // no worries if none.
    }
}

/// # Safety
///
/// The script must exist, and `label` must be a C string.
pub unsafe fn RAD_FindStateByLabel(
    scr: *mut rad_script_t,
    label: *const c_char,
) -> *mut rts_state_t {
    unsafe {
        let mut st = (*scr).first_state;
        while !st.is_null() {
            if !(*st).label.is_null() && is_same_name((*st).label, label) {
                return st;
            }
            st = (*st).next;
        }
        // NOTE: no error message, unlike the other Find funcs
        ptr::null_mut()
    }
}

/// Looks for all current triggers with the given tag number, and
/// either enables them or disables them (based on `disable').
/// Actor can be NULL.
#[unsafe(no_mangle)]
pub extern "C" fn RAD_EnableByTag(_actor: *mut mobj_t, tag: c_int, disable: bool) {
    if tag <= 0 {
        I_Error(&format!("INTERNAL ERROR: RAD_EnableByTag: bad tag {tag}\n"));
    }
    unsafe {
        let mut trig = active_triggers;
        while !trig.is_null() {
            if (*(*trig).info).tag == tag {
                break;
            }
            trig = (*trig).next;
        }

        // were there any ?
        while !trig.is_null() {
            (*trig).disabled = disable;
            trig = (*trig).tag_next;
        }
    }
}

/// # Safety
///
/// Both must exist.
pub unsafe fn RAD_WithinRadius(mo: *mut mobj_t, r: *mut rad_script_t) -> bool {
    let (mo, r) = unsafe { (&*mo, &*r) };
    if r.rad_x >= 0.0 && (r.x - mo.x).abs() > r.rad_x + mo.radius {
        return false;
    }
    if r.rad_y >= 0.0 && (r.y - mo.y).abs() > r.rad_y + mo.radius {
        return false;
    }
    // MO_MIDZ
    let midz = mo.z + mo.height / 2.0;
    if r.rad_z >= 0.0 && (r.z - midz).abs() > r.rad_z + mo.height / 2.0 {
        return false;
    }
    true
}

unsafe fn RAD_AlivePlayers() -> c_int {
    let mut result = 0;
    for pnum in 0..MAXPLAYERS {
        unsafe {
            let p = players[pnum];
            if !p.is_null() && (*p).playerstate != PST_DEAD {
                result |= 1 << pnum;
            }
        }
    }
    result
}

unsafe fn RAD_AllPlayersInRadius(r: *mut rad_script_t, mask: c_int) -> c_int {
    let mut result = 0;
    for pnum in 0..MAXPLAYERS {
        unsafe {
            let p = players[pnum];
            if !p.is_null() && mask & (1 << pnum) != 0 && RAD_WithinRadius((*p).mo, r) {
                result |= 1 << pnum;
            }
        }
    }
    result
}

unsafe fn RAD_AllPlayersUsing(mask: c_int) -> c_int {
    let mut result = 0;
    for pnum in 0..MAXPLAYERS {
        unsafe {
            let p = players[pnum];
            if !p.is_null() && (*p).usedown {
                result |= 1 << pnum;
            }
        }
    }
    result & mask
}

unsafe fn RAD_AllPlayersCheckCond(r: *mut rad_script_t, mask: c_int) -> c_int {
    let mut result = 0;
    for pnum in 0..MAXPLAYERS {
        unsafe {
            let p = players[pnum];
            if !p.is_null() && mask & (1 << pnum) != 0 && G_CheckConditions((*p).mo, (*r).cond_trig)
            {
                result |= 1 << pnum;
            }
        }
    }
    result
}

unsafe fn RAD_CheckBossTrig(cond: *mut s_ondeath_t) -> bool {
    unsafe {
        // lookup thing type if we haven't already done so
        if (*cond).cached_info.is_null() {
            (*cond).cached_info = if !(*cond).thing_name.is_null() {
                bridge_mobjtype((*cond).thing_name)
            } else {
                let info = bridge_mobjtype_by_number((*cond).thing_type);
                if info.is_null() {
                    I_Error(&format!(
                        "RTS ONDEATH: Unknown thing type {}.\n",
                        (*cond).thing_type
                    ));
                }
                info
            };
        }

        // scan the remaining mobjs to see if all bosses are dead
        let mut count = 0;
        let mut mo = mobjlisthead;
        while !mo.is_null() {
            if (*mo).info == (*cond).cached_info && (*mo).health > 0.0 {
                count += 1;

                if count > (*cond).threshhold {
                    return false;
                }
            }
            mo = (*mo).next;
        }
        true
    }
}

unsafe fn RAD_CheckHeightTrig(trig: *mut rad_trigger_t, cond: *mut s_onheight_t) -> bool {
    unsafe {
        // lookup sector if we haven't already done so
        if (*cond).cached_sector.is_null() {
            let number = (*cond).sec_num;
            (*cond).cached_sector = if number >= 0 {
                if number >= numsectors {
                    I_Error(&format!("RTS ONHEIGHT: no such sector {number}.\n"));
                }
                sectors.add(number as usize)
            } else {
                let info = (*trig).info;
                (*R_PointInSubsector((*info).x, (*info).y)).sector
            };
        }

        let sector = (*cond).cached_sector;
        let h = if (*cond).is_ceil {
            (*sector).c_h
        } else {
            (*sector).f_h
        };
        (*cond).z1 <= h && h <= (*cond).z2
    }
}

/// # Safety
///
/// The thing must exist and have a path.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn RAD_CheckReachedTrigger(thing: *mut mobj_t) -> bool {
    unsafe {
        let scr = (*thing).path_trigger;

        if !RAD_WithinRadius(thing, scr) {
            return false;
        }

        // Thing has reached this path node. Update so it starts following
        // the next node.  Handle any PATH_EVENT too.  Enable the associated
        // trigger (could be none if there were no states).

        let trig = RAD_FindTriggerByScript(scr);

        if !trig.is_null() {
            (*trig).disabled = false;
        }

        if !(*scr).path_event_label.is_null() {
            let state = P_MobjFindLabel(thing, (*scr).path_event_label);

            if state != 0 {
                P_SetMobjStateDeferred(thing, state + (*scr).path_event_offset, 0);
            }
        }

        let choice = match (*scr).next_path_total {
            0 => {
                (*thing).path_trigger = ptr::null_mut();
                return true;
            }
            1 => 0,
            total => P_Random() % total,
        };

        let mut path = (*scr).next_in_path;
        SYS_ASSERT!(!path.is_null());

        for _ in 0..choice {
            path = (*path).next;
            SYS_ASSERT!(!path.is_null());
        }

        if (*path).cached_scr.is_null() {
            (*path).cached_scr = RAD_FindScriptByName((*scr).mapid, (*path).name);
        }

        (*thing).path_trigger = (*path).cached_scr;
        true
    }
}

unsafe fn DoRemoveTrigger(trig: *mut rad_trigger_t) {
    unsafe {
        let (next, prev) = ((*trig).next, (*trig).prev);
        let (tag_next, tag_prev) = ((*trig).tag_next, (*trig).tag_prev);

        // handle tag linkage
        if !tag_next.is_null() {
            (*tag_next).tag_prev = tag_prev;
        }
        if !tag_prev.is_null() {
            (*tag_prev).tag_next = tag_next;
        }

        // unlink and free it
        if !next.is_null() {
            (*next).prev = prev;
        }
        if !prev.is_null() {
            (*prev).next = next;
        } else {
            active_triggers = next;
        }

        S_StopFX(&mut (*trig).sfx_origin);

        // FIXME: delete !
        bridge_delete_trigger(trig);
    }
}

/// Checks everything which must be true before a trigger is activated.  Returns the
/// players who activate it.  A trigger which is immediate does not need any.  Part of
/// `RAD_RunTriggers`.
unsafe fn find_activators(trig: *mut rad_trigger_t) -> Option<c_int> {
    unsafe {
        let info = (*trig).info;
        let mut mask = RAD_AlivePlayers();

        // Immediate triggers are just that. Immediate.
        // Not within range so skip it.
        //
        if !(*info).tagged_immediate {
            mask = RAD_AllPlayersInRadius(info, mask);
            if mask == 0 {
                return None;
            }
        }

        // Check for use key trigger.
        if (*info).tagged_use {
            mask = RAD_AllPlayersUsing(mask);
            if mask == 0 {
                return None;
            }
        }

        // height check...
        let mut cur = (*info).height_trig;
        while !cur.is_null() {
            if !RAD_CheckHeightTrig(trig, cur) {
                return None;
            }
            cur = (*cur).next;
        }

        // ondeath check...
        let mut cur = (*info).boss_trig;
        while !cur.is_null() {
            if !RAD_CheckBossTrig(cur) {
                return None;
            }
            cur = (*cur).next;
        }

        // condition check...
        if !(*info).cond_trig.is_null() {
            mask = RAD_AllPlayersCheckCond(info, mask);
            if mask == 0 {
                return None;
            }
        }
        Some(mask)
    }
}

/// Radius Trigger Event handler.
///
/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn RAD_RunTriggers() {
    unsafe {
        // Start looking through the trigger list.
        let mut next = active_triggers;
        while !next.is_null() {
            let trig = next;
            next = (*trig).next;

            // stop running all triggers when an RTS menu becomes active
            if rts_menuactive {
                break;
            }

            // Don't process, if disabled
            if (*trig).disabled {
                continue;
            }

            // Handle repeat delay (from TAGGED_REPEATABLE).  This must be
            // done *before* all the condition checks, and that's what makes
            // it different from `wait_tics'.
            //
            if (*trig).repeat_delay > 0 {
                (*trig).repeat_delay -= 1;
                continue;
            }

            let info = (*trig).info;

            // Independent, means you don't have to stay within the trigger
            // radius for it to operate, It will operate on it's own.

            if !((*info).tagged_independent && (*trig).activated) {
                let mask = find_activators(trig);
                let Some(mask) = mask else {
                    continue;
                };
                (*trig).activated = true;
                (*trig).acti_players = mask;
            }

            // If we are waiting, decrement count and skip it.
            // Note that we must do this *after* all the condition checks.
            //
            if (*trig).wait_tics > 0 {
                (*trig).wait_tics -= 1;
                continue;
            }

            // Waiting until monsters are dead?
            while (*trig).wait_tics == 0 && (*trig).wud_count <= 0 {
                // Execute current command
                let state = (*trig).state;
                SYS_ASSERT!(!state.is_null());

                // move to next state.  We do this NOW since the action itself
                // may want to change the trigger's state (to support GOTO type
                // actions and other possibilities).
                //
                (*trig).state = (*state).next;

                if let Some(action) = (*state).action {
                    action(trig, (*state).param);
                }

                if (*trig).state.is_null() {
                    break;
                }

                (*trig).wait_tics = (*trig).wait_tics.wrapping_add((*(*trig).state).tics);

                if (*trig).disabled || rts_menuactive {
                    break;
                }
            }

            if !(*trig).state.is_null() {
                continue;
            }

            // we've reached the end of the states.  Delete the trigger unless
            // it is Tagged_Repeatable and has some more repeats left.
            //
            if (*info).repeat_count != REPEAT_FOREVER {
                (*trig).repeats_left -= 1;
            }

            if (*trig).repeats_left > 0 {
                (*trig).state = (*info).first_state;
                (*trig).wait_tics = (*(*trig).state).tics;
                (*trig).repeat_delay = (*info).repeat_delay;
                continue;
            }

            DoRemoveTrigger(trig);
        }
    }
}

/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn RAD_MonsterIsDead(mo: *mut mobj_t) {
    unsafe {
        if (*mo).hyperflags & HF_WAIT_UNTIL_DEAD == 0 {
            return;
        }
        (*mo).hyperflags &= !HF_WAIT_UNTIL_DEAD;

        let mut trig = active_triggers;
        while !trig.is_null() {
            if (*trig).wud_tag == (*mo).tag {
                (*trig).wud_count -= 1;
            }
            trig = (*trig).next;
        }
    }
}

/// Called from RAD_SpawnTriggers to set the tag_next & tag_prev fields
/// of each rad_trigger_t, keeping all triggers with the same tag in a
/// linked list for faster handling.
///
/// # Safety
///
/// The trigger must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn RAD_GroupTriggerTags(trig: *mut rad_trigger_t) {
    unsafe {
        (*trig).tag_next = ptr::null_mut();
        (*trig).tag_prev = ptr::null_mut();

        // find first trigger with the same tag #
        let mut cur = active_triggers;
        while !cur.is_null() {
            if cur != trig && (*(*cur).info).tag == (*(*trig).info).tag {
                break;
            }
            cur = (*cur).next;
        }

        if cur.is_null() {
            return;
        }

        // link it in

        (*trig).tag_next = cur;
        (*trig).tag_prev = (*cur).tag_prev;

        if !(*cur).tag_prev.is_null() {
            (*(*cur).tag_prev).tag_next = trig;
        }

        (*cur).tag_prev = trig;
    }
}

/// # Safety
///
/// `map_name` must be a C string.  `RAD_ClearTriggers` must have been called.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn RAD_SpawnTriggers(map_name: *const c_char) {
    unsafe {
        let map_name = CStr::from_ptr(map_name);
        let mut next = r_scripts;
        while !next.is_null() {
            let scr = next;
            next = (*scr).next;

            // This is from a different map!
            let mapid = CStr::from_ptr((*scr).mapid);
            if map_name != mapid && mapid != c"ALL" {
                continue;
            }

            // -AJA- 1999/09/25: Added skill checks.
            if !G_CheckWhenAppear((*scr).appear) {
                continue;
            }

            // -AJA- 2000/02/03: Added player num checks.
            if numplayers < (*scr).min_players || numplayers > (*scr).max_players {
                continue;
            }

            // ignore empty scripts (e.g. path nodes)
            if (*scr).first_state.is_null() {
                continue;
            }

            // OK, spawn new dynamic trigger.  All its fields are 0.
            let trig = bridge_new_trigger();

            (*trig).info = scr;
            (*trig).disabled = (*scr).tagged_disabled;
            let count = (*scr).repeat_count;
            (*trig).repeats_left = if count < 0 || count == REPEAT_FOREVER {
                1
            } else {
                count
            };

            RAD_GroupTriggerTags(trig);

            // initialise state machine
            (*trig).state = (*scr).first_state;
            (*trig).wait_tics = (*(*scr).first_state).tics;

            // link it in
            (*trig).next = active_triggers;
            if !active_triggers.is_null() {
                (*active_triggers).prev = trig;
            }
            active_triggers = trig;
        }
    }
}

unsafe fn RAD_ClearCachedInfo() {
    unsafe {
        let mut scr = r_scripts;
        while !scr.is_null() {
            // clear ONDEATH cached info
            let mut d_cur = (*scr).boss_trig;
            while !d_cur.is_null() {
                (*d_cur).cached_info = ptr::null();
                d_cur = (*d_cur).next;
            }

            // clear ONHEIGHT cached info
            let mut h_cur = (*scr).height_trig;
            while !h_cur.is_null() {
                (*h_cur).cached_sector = ptr::null_mut();
                h_cur = (*h_cur).next;
            }
            scr = (*scr).next;
        }
    }
}

/// # Safety
///
/// Nothing may use the triggers afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn RAD_ClearTriggers() {
    unsafe {
        // remove all dynamic triggers
        while !active_triggers.is_null() {
            let trig = active_triggers;
            active_triggers = (*trig).next;

            bridge_delete_trigger(trig);
        }

        RAD_ClearCachedInfo();
        RAD_ResetTips();
    }
}
