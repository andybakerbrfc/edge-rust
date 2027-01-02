//! EDGE Radius Trigger Actions
//!
//!  Copyright (c) 1999-2009  The EDGE Team.
//!  GPL version 2 or later.
//!
//! A translation of the actions in `cpp/src/rad_act.cc` which change the game.  Tips and
//! menus are still there, because they draw.
//!
//! -AJA- 1999/10/24: Split these off from the rad_trig.c file.

#![allow(non_snake_case, non_upper_case_globals)]

use std::ffi::{c_int, c_void};
use std::ptr;

use edge_parse::domain::to_integer;
use log::{debug, warn};

use crate::bridge::I_Error;
use crate::m_math::M_ATan;
use crate::play::SYS_ASSERT;
use crate::play::constants::{
    FX_Boss, INS_Flat, INS_Texture, MLF_BlockMonsters, MLF_Blocking, MLF_ShootBlock,
    MLF_SightBlock, SNCAT_Level,
};
use crate::play::cpp::{
    G_CheckWhenAppear, G_ExitLevel, G_ExitToLevel, G_SecretExitLevel, R_ComputeSkyHeights,
    S_ChangeMusic, S_StartFX, S_StopFX, W_ImageLookup, bridge_exit_to_hub_name, bridge_mobjtype,
    bridge_mobjtype_by_number, consoleplayer, gameskill, level_flags, numplayers, players,
    sky_image, skyflatimage,
};
use crate::play::ddf::line::line_Any;
use crate::play::ddf::thing::{EF_EXTRA, EF_MONSTER, HF_WAIT_UNTIL_DEAD, MF_AMBUSH};
use crate::play::e_player::{MAXPLAYERS, player_t};
use crate::play::p_inter::{P_DamageMobj, P_GiveBenefitList};
use crate::play::p_map::{P_CheckAbsPosition, P_CheckSolidSectorMove, P_SolidSectorMove};
use crate::play::p_mobj::{
    P_MobjCreateObject, P_MobjFindLabel, P_RemoveMobj, P_SetMobjDirAndSpeed,
    P_SetMobjStateDeferred, mobj_t, mobjlisthead,
};
use crate::play::p_setup::{lines, numlines, numsectors, sectors};
use crate::play::p_spec::{P_FindSectorFromTag, P_RemoteActivation};
use crate::play::p_user::P_UpdateTotalArmour;
use crate::play::r_defs::{line_t, sector_t};
use crate::play::r_misc::R_PointInSubsector;
use crate::play::rad_defs::*;
use crate::play::rad_trig::{
    RAD_EnableByTag, RAD_FindStateByLabel, RAD_FindTriggerByName, RAD_WithinRadius, is_same_name,
    name_of,
};
use crate::random::P_RandomTest;

/// `ONFLOORZ`
const ONFLOORZ: f32 = i32::MIN as f32;

// SAFETY, for this module: only `RAD_RunTriggers` calls the actions, on the main thread
// and while a level is loaded.  `param` is the structure which belongs to the action, see
// `src/script_export.rs`.

/// The players inside the radius of the trigger.
unsafe fn players_within_radius(R: *mut rad_trigger_t) -> impl Iterator<Item = *mut player_t> {
    (0..MAXPLAYERS).filter_map(move |pnum| unsafe {
        let p = players[pnum];
        (!p.is_null() && RAD_WithinRadius((*p).mo, (*R).info)).then_some(p)
    })
}

unsafe fn GetWhoDunnit(R: *mut rad_trigger_t) -> *mut player_t {
    unsafe {
        // this IS NOT CORRECT, but matches old behavior
        if numplayers == 1 {
            return players[consoleplayer as usize];
        }

        if (*R).acti_players == 0 {
            return ptr::null_mut();
        }

        // does the activator list have only one player?
        // if so, return that one.
        for pnum in 0..MAXPLAYERS {
            if (*R).acti_players == 1 << pnum {
                return players[pnum];
            }
        }

        // there are multiple players who triggered the script.
        // one option: select one of them (round robin style).
        // However the following is probably more correct.
        ptr::null_mut()
    }
}

/// The object of [`GetWhoDunnit`].
unsafe fn activator(R: *mut rad_trigger_t) -> *mut mobj_t {
    unsafe {
        let player = GetWhoDunnit(R);
        if player.is_null() {
            ptr::null_mut()
        } else {
            (*player).mo
        }
    }
}

pub unsafe extern "C" fn RAD_ActNOP(_R: *mut rad_trigger_t, _param: *mut c_void) {
    // No Operation
}

pub unsafe extern "C" fn RAD_ActSpawnThing(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let t = &*param.cast::<s_thing_t>();

        // These *MUST* happen to everyone to keep netgames consistent.
        // Spawn a new map object.

        let minfo = if !t.thing_name.is_null() {
            bridge_mobjtype(t.thing_name)
        } else {
            bridge_mobjtype_by_number(t.thing_type)
        };

        if minfo.is_null() {
            if !t.thing_name.is_null() {
                let name = name_of(t.thing_name);
                warn!("Unknown thing type: {name} in RTS trigger.");
            } else {
                warn!("Unknown thing type: {} in RTS trigger.", t.thing_type);
            }
            return;
        }

        // -AJA- 2007/09/04: allow individual when_appear flags
        if !G_CheckWhenAppear(t.appear) {
            return;
        }

        // -AJA- 1999/10/02: -nomonsters check.
        if level_flags.nomonsters && (*minfo).extendedflags & EF_MONSTER != 0 {
            return;
        }

        // -AJA- 1999/10/07: -noextra check.
        if !level_flags.have_extra && (*minfo).extendedflags & EF_EXTRA != 0 {
            return;
        }

        // -AJA- 1999/09/11: Support for supplying Z value.

        if t.spawn_effect {
            P_MobjCreateObject(t.x, t.y, t.z, (*minfo).respawneffect);
        }

        let mo = P_MobjCreateObject(t.x, t.y, t.z, minfo);

        // -ACB- 1998/07/10 New Check, so that spawned mobj's don't
        //                  spawn somewhere where they should not.
        if !P_CheckAbsPosition(mo, (*mo).x, (*mo).y, (*mo).z) {
            P_RemoveMobj(mo);
            return;
        }

        P_SetMobjDirAndSpeed(mo, t.angle, t.slope, 0.0);

        (*mo).tag = t.tag;

        (*mo).spawnpoint.x = t.x;
        (*mo).spawnpoint.y = t.y;
        (*mo).spawnpoint.z = t.z;
        (*mo).spawnpoint.angle = t.angle;
        (*mo).spawnpoint.vertangle = M_ATan(t.slope);
        (*mo).spawnpoint.info = minfo;
        (*mo).spawnpoint.flags = if t.ambush { MF_AMBUSH } else { 0 };
        (*mo).spawnpoint.tag = t.tag;

        if t.ambush {
            (*mo).flags |= MF_AMBUSH;
        }

        // -AJA- 1999/09/25: If radius trigger is a path node, then
        //       setup the thing to follow the path.

        if !(*(*R).info).next_in_path.is_null() {
            (*mo).path_trigger = (*R).info;
        }
    }
}

pub unsafe extern "C" fn RAD_ActDamagePlayers(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let damage = &*param.cast::<s_damagep_t>();

        // Make sure these can happen to everyone within the radius.
        // Damage the player(s)
        for p in players_within_radius(R) {
            let null = ptr::null_mut();
            P_DamageMobj(
                (*p).mo,
                null,
                null,
                damage.damage_amount,
                ptr::null(),
                false,
            );
        }
    }
}

pub unsafe extern "C" fn RAD_ActHealPlayers(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let heal = &*param.cast::<s_healp_t>();

        // Heal the player(s)
        for p in players_within_radius(R) {
            if (*p).health >= heal.limit {
                continue;
            }

            if (*p).health + heal.heal_amount >= heal.limit {
                (*p).health = heal.limit;
            } else {
                (*p).health += heal.heal_amount;
            }

            (*(*p).mo).health = (*p).health;
        }
    }
}

pub unsafe extern "C" fn RAD_ActArmourPlayers(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let armour = &*param.cast::<s_armour_t>();

        // Armour for player(s)
        for p in players_within_radius(R) {
            let slack = armour.limit - (*p).totalarmour;

            if slack <= 0.0 {
                continue;
            }

            let amount = &mut (*p).armours[armour.r#type as usize];
            *amount += armour.armour_amount;

            if *amount > slack {
                *amount = slack;
            }

            P_UpdateTotalArmour(p);
        }
    }
}

pub unsafe extern "C" fn RAD_ActBenefitPlayers(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let be = &*param.cast::<s_benefit_t>();

        for p in players_within_radius(R) {
            P_GiveBenefitList(p, ptr::null_mut(), be.benefit, be.lose_it);
        }
    }
}

pub unsafe extern "C" fn RAD_ActDamageMonsters(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let mon = &*param.cast::<s_damage_monsters_t>();

        let mut info = ptr::null();
        let tag = mon.thing_tag;

        if !mon.thing_name.is_null() {
            info = bridge_mobjtype(mon.thing_name);
        } else if mon.thing_type > 0 {
            info = bridge_mobjtype_by_number(mon.thing_type);

            if info.is_null() {
                I_Error(&format!(
                    "RTS DAMAGE_MONSTERS: Unknown thing type {}.\n",
                    mon.thing_type
                ));
            }
        }

        // scan the mobj list
        // FIXME: optimise for fixed-sized triggers

        let source = activator(R);

        let mut next = mobjlisthead;
        while !next.is_null() {
            let mo = next;
            next = (*mo).next;

            if !info.is_null() && (*mo).info != info {
                continue;
            }

            if tag != 0 && (*mo).tag != tag {
                continue;
            }

            if (*mo).extendedflags & EF_MONSTER == 0 || (*mo).health <= 0.0 {
                continue;
            }

            if !RAD_WithinRadius(mo, (*R).info) {
                continue;
            }

            let null = ptr::null_mut();
            P_DamageMobj(mo, null, source, mon.damage_amount, ptr::null(), false);
        }
    }
}

pub unsafe extern "C" fn RAD_ActThingEvent(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let tev = &*param.cast::<s_thing_event_t>();

        let mut info = ptr::null();
        let tag = tev.thing_tag;

        if !tev.thing_name.is_null() {
            info = bridge_mobjtype(tev.thing_name);

            if info.is_null() {
                let name = name_of(tev.thing_name);
                I_Error(&format!("RTS THING_EVENT: Unknown thing name '{name}'.\n"));
            }
        } else if tev.thing_type > 0 {
            info = bridge_mobjtype_by_number(tev.thing_type);

            if info.is_null() {
                I_Error(&format!(
                    "RTS THING_EVENT: Unknown thing type {}.\n",
                    tev.thing_type
                ));
            }
        }

        // scan the mobj list
        // FIXME: optimise for fixed-sized triggers

        let mut next = mobjlisthead;
        while !next.is_null() {
            let mo = next;
            next = (*mo).next;

            if !info.is_null() && (*mo).info != info {
                continue;
            }

            if tag != 0 && (*mo).tag != tag {
                continue;
            }

            // ignore certain things (e.g. corpses)
            if (*mo).health <= 0.0 {
                continue;
            }

            if !RAD_WithinRadius(mo, (*R).info) {
                continue;
            }

            let state = P_MobjFindLabel(mo, tev.label);

            if state != 0 {
                P_SetMobjStateDeferred(mo, state.wrapping_add(tev.offset), 0);
            }
        }
    }
}

pub unsafe extern "C" fn RAD_ActGotoMap(_R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let go = &*param.cast::<s_gotomap_t>();

        // Warp to level n
        if go.is_hub {
            bridge_exit_to_hub_name(go.map_name, go.tag);
        } else {
            G_ExitToLevel(go.map_name, 5, go.skip_all);
        }
    }
}

pub unsafe extern "C" fn RAD_ActExitLevel(_R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let exit = &*param.cast::<s_exit_t>();

        if exit.is_secret {
            G_SecretExitLevel(exit.exittime);
        } else {
            G_ExitLevel(exit.exittime);
        }
    }
}

pub unsafe extern "C" fn RAD_ActPlaySound(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let ambient = &*param.cast::<s_sound_t>();

        let flags = if ambient.kind == PSOUND_BossMan {
            FX_Boss
        } else {
            0
        };

        // Ambient sound
        (*R).sfx_origin.x = ambient.x;
        (*R).sfx_origin.y = ambient.y;

        (*R).sfx_origin.z = if ambient.z == ONFLOORZ {
            (*(*R_PointInSubsector(ambient.x, ambient.y)).sector).f_h
        } else {
            ambient.z
        };

        S_StartFX(ambient.sfx, SNCAT_Level, &mut (*R).sfx_origin, flags);
    }
}

pub unsafe extern "C" fn RAD_ActKillSound(R: *mut rad_trigger_t, _param: *mut c_void) {
    unsafe { S_StopFX(&mut (*R).sfx_origin) };
}

pub unsafe extern "C" fn RAD_ActChangeMusic(_R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let music = &*param.cast::<s_music_t>();

        S_ChangeMusic(music.playnum, music.looping);
    }
}

/// Has the sector a line with this tag?  Part of `RAD_ActChangeTex`.
unsafe fn has_line_with_tag(sector: *mut sector_t, tag: c_int) -> bool {
    unsafe { (0..(*sector).linecount as usize).any(|i| (**(*sector).lines.add(i)).tag == tag) }
}

pub unsafe extern "C" fn RAD_ActChangeTex(_R: *mut rad_trigger_t, param: *mut c_void) {
    SYS_ASSERT!(!param.is_null());
    unsafe {
        let ctex = &*param.cast::<s_changetex_t>();

        // find texture or flat
        let space = if ctex.what >= CHTEX_Floor {
            INS_Flat
        } else {
            INS_Texture
        };
        let image = W_ImageLookup(ctex.texname.as_ptr(), space, 0);

        if ctex.what == CHTEX_Sky {
            if !image.is_null() {
                sky_image = image;
            }
            return;
        }

        // handle the floor/ceiling case
        if ctex.what >= CHTEX_Floor {
            let mut must_recompute_sky = false;

            let mut next = P_FindSectorFromTag(ctex.tag);
            while !next.is_null() {
                let tsec = next;
                next = (*tsec).tag_next;

                if ctex.subtag != 0 && !has_line_with_tag(tsec, ctex.subtag) {
                    continue;
                }

                if ctex.what == CHTEX_Floor {
                    (*tsec).floor.image = image;
                } else {
                    (*tsec).ceil.image = image;
                }

                if image == skyflatimage {
                    must_recompute_sky = true;
                }
            }

            if must_recompute_sky {
                R_ComputeSkyHeights();
            }
            return;
        }

        // handle the line changers
        for i in 0..numlines as usize {
            let line = lines.add(i);
            let side = if ctex.what <= CHTEX_RightLower {
                (*line).side[0]
            } else {
                (*line).side[1]
            };

            if (*line).tag != ctex.tag || side.is_null() {
                continue;
            }

            if ctex.subtag != 0 && (*(*side).sector).tag != ctex.subtag {
                continue;
            }

            match ctex.what {
                CHTEX_RightUpper | CHTEX_LeftUpper => (*side).top.image = image,
                CHTEX_RightMiddle | CHTEX_LeftMiddle => (*side).middle.image = image,
                CHTEX_RightLower | CHTEX_LeftLower => (*side).bottom.image = image,
                _ => (),
            }
        }
    }
}

pub unsafe extern "C" fn RAD_ActSkill(_R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let skill = &*param.cast::<s_skill_t>();

        // Skill selection trigger function
        // -ACB- 1998/07/30 replaced respawnmonsters with respawnsetting.
        // -ACB- 1998/08/27 removed fastparm temporaryly.

        gameskill = skill.skill;

        level_flags.fastparm = skill.fastmonsters;
        level_flags.respawn = skill.respawn;
    }
}

unsafe fn MoveOneSector(sec: *mut sector_t, t: &s_movesector_t) {
    unsafe {
        let dh = if t.relative {
            t.value
        } else if t.is_ceiling {
            t.value - (*sec).c_h
        } else {
            t.value - (*sec).f_h
        };

        if !P_CheckSolidSectorMove(sec, t.is_ceiling, dh) {
            return;
        }

        P_SolidSectorMove(sec, t.is_ceiling, dh, 10, false);
    }
}

/// The sectors of an action: the one with the number if `tag` is 0, or all with this tag.
/// Part of `RAD_ActMoveSector` and `RAD_ActLightSector`.
unsafe fn sectors_of(command: &str, tag: c_int, secnum: c_int) -> Vec<*mut sector_t> {
    unsafe {
        // SectorV and SectorL compatibility
        if tag == 0 {
            if secnum < 0 || secnum >= numsectors {
                I_Error(&format!("RTS {command}: no such sector {secnum}.\n"));
            }
            return vec![sectors.add(secnum as usize)];
        }

        // OPTIMISE !
        let all = (0..numsectors as usize).map(|i| sectors.add(i));
        all.filter(|&sector| (*sector).tag == tag).collect()
    }
}

pub unsafe extern "C" fn RAD_ActMoveSector(_R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let t = &*param.cast::<s_movesector_t>();

        for sector in sectors_of("SECTORV", t.tag, t.secnum) {
            MoveOneSector(sector, t);
        }
    }
}

unsafe fn LightOneSector(sec: *mut sector_t, t: &s_lightsector_t) {
    // I_ROUND
    let value = if t.value < 0.0 {
        t.value - 0.5
    } else {
        t.value + 0.5
    };
    let value = to_integer(value);
    unsafe {
        let light = &mut (*sec).props.lightlevel;
        *light = if t.relative {
            light.wrapping_add(value)
        } else {
            value
        };
    }
}

pub unsafe extern "C" fn RAD_ActLightSector(_R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let t = &*param.cast::<s_lightsector_t>();

        for sector in sectors_of("SECTORL", t.tag, t.secnum) {
            LightOneSector(sector, t);
        }
    }
}

pub unsafe extern "C" fn RAD_ActEnableScript(_R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let t = &*param.cast::<s_enabler_t>();

        // Enable/Disable Scripts
        if !t.script_name.is_null() {
            let other = RAD_FindTriggerByName(t.script_name);

            if other.is_null() {
                return;
            }

            (*other).disabled = t.new_disabled;
        } else {
            RAD_EnableByTag(ptr::null_mut(), t.tag, t.new_disabled);
        }
    }
}

pub unsafe extern "C" fn RAD_ActActivateLinetype(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let t = &*param.cast::<s_lineactivator_t>();

        P_RemoteActivation(activator(R), t.typenum, t.tag, 0, line_Any);
    }
}

/// All lines with this tag.
unsafe fn lines_with_tag(tag: c_int) -> impl Iterator<Item = *mut line_t> {
    unsafe {
        let all = (0..numlines as usize).map(|i| lines.add(i));
        all.filter(move |&ld| (*ld).tag == tag)
    }
}

pub unsafe extern "C" fn RAD_ActUnblockLines(_R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let ub = &*param.cast::<s_lineunblocker_t>();

        for ld in lines_with_tag(ub.tag) {
            if (*ld).side[0].is_null() || (*ld).side[1].is_null() {
                continue;
            }

            // clear standard flags
            (*ld).flags &= !(MLF_Blocking | MLF_BlockMonsters);

            // clear EDGE's extended lineflags too
            (*ld).flags &= !(MLF_SightBlock | MLF_ShootBlock);
        }
    }
}

pub unsafe extern "C" fn RAD_ActBlockLines(_R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let ub = &*param.cast::<s_lineunblocker_t>();

        for ld in lines_with_tag(ub.tag) {
            // set standard flags
            (*ld).flags |= MLF_Blocking | MLF_BlockMonsters;
        }
    }
}

/// Continues at another state.  Part of `RAD_ActJump` and `RAD_ActJumpOn`.
unsafe fn jump_to(R: *mut rad_trigger_t, state: *mut rts_state_t) {
    unsafe {
        (*R).state = state;

        // Jumps have a one tic surcharge, to prevent accidental infinite
        // loops within radius scripts.
        (*R).wait_tics += 1;
    }
}

pub unsafe extern "C" fn RAD_ActJump(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let t = &mut *param.cast::<s_jump_t>();

        if !P_RandomTest(t.random_chance) {
            return;
        }

        if t.cache_state.is_null() {
            // FIXME: do this in a post-parsing analysis
            t.cache_state = RAD_FindStateByLabel((*R).info, t.label);

            if t.cache_state.is_null() {
                I_Error(&format!(
                    "RTS: No such label `{}' for JUMP primitive.\n",
                    name_of(t.label)
                ));
            }
        }

        jump_to(R, t.cache_state);
    }
}

pub unsafe extern "C" fn RAD_ActSleep(R: *mut rad_trigger_t, _param: *mut c_void) {
    unsafe { (*R).disabled = true };
}

pub unsafe extern "C" fn RAD_ActRetrigger(R: *mut rad_trigger_t, _param: *mut c_void) {
    unsafe {
        (*R).activated = false;
        (*R).acti_players = 0;
    }
}

pub unsafe extern "C" fn RAD_ActJumpOn(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let jm = &*param.cast::<s_jump_on_t>();

        let count = jm
            .labels
            .iter()
            .take_while(|label| !label.is_null())
            .count();

        if (*R).menu_result < 1 || (*R).menu_result > count as c_int {
            return;
        }

        let label = jm.labels[(*R).menu_result as usize - 1];

        // FIXME: do this in a post-parsing analysis
        let cache_state = RAD_FindStateByLabel((*R).info, label);

        if cache_state.is_null() {
            I_Error(&format!(
                "RTS: No such label `{}' for JUMP_ON primitive.\n",
                name_of(label)
            ));
        }

        jump_to(R, cache_state);
    }
}

pub unsafe extern "C" fn RAD_ActWaitUntilDead(R: *mut rad_trigger_t, param: *mut c_void) {
    unsafe {
        let wud = &*param.cast::<s_wait_until_dead_t>();

        (*R).wud_tag = wud.tag;
        (*R).wud_count = 0;

        // WUD_Match
        let is_match = |name| {
            let names = wud.mon_names.iter().filter(|name| !name.is_null());
            names.into_iter().any(|&wanted| is_same_name(name, wanted))
        };

        // find all matching monsters
        let mut next = mobjlisthead;
        while !next.is_null() {
            let mo = next;
            next = (*mo).next;

            if (*mo).info.is_null() || (*mo).health <= 0.0 {
                continue;
            }

            let name = (*(*mo).info).name.data;
            if name.is_null() || !is_match(name) {
                continue;
            }

            if !RAD_WithinRadius(mo, (*R).info) {
                continue;
            }

            // mark the monster
            (*mo).hyperflags |= HF_WAIT_UNTIL_DEAD;
            (*mo).tag = wud.tag;

            (*R).wud_count += 1;
        }

        if (*R).wud_count == 0 {
            let name = name_of(wud.mon_names[0]);
            debug!("RTS: waiting forever, no {name} found");
            (*R).wud_count = 1;
        }
    }
}
