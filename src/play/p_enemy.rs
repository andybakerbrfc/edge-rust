//! Enemy thinking, AI.
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_enemy.cc`.
//!
//! -KM- 1998/09/27 Sounds.ddf stuff
//!
//! -AJA- 1999/07/21: Replaced some non-critical P_Randoms with M_Random,
//!       and removed some X_Random()-X_Random() things.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::ffi::{CStr, c_int};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};

use log::warn;

use crate::bridge::I_Error;
use crate::m_math::{M_Cos, M_Sin, angle_t};
use crate::play::SYS_ASSERT;
use crate::play::constants::{
    ANG180, DI_EAST, DI_NODIR, DI_NORTH, DI_NORTHEAST, DI_NORTHWEST, DI_SOUTH, DI_SOUTHEAST,
    DI_SOUTHWEST, DI_WEST, MLF_SoundBlock, MLF_TwoSided, S_NULL, TICRATE, sk_easy,
};
use crate::play::cpp::{G_ExitLevel, S_StartFX, bridge_mobjtype, bridge_sfx, gameskill, players};
use crate::play::ddf::attack::ATK_SHOOTTOSPOT;
use crate::play::ddf::states::SFF_Model;
use crate::play::ddf::thing::{EF_GRAVFALL, MF_FLOAT, MF_INFLOAT, mobjtype_c};
use crate::play::e_player::{MAXPLAYERS, player_t};
use crate::play::p_action::P_ActRangeAttack;
use crate::play::p_map::{
    P_SpecHitCount, P_TeleportMove, P_TryMove, blockline, float_destz, floatok, for_each_spechit,
};
use crate::play::p_maputl::P_ApproxDistance_2D;
use crate::play::p_mobj::{
    P_MobjCreateObject, P_MobjGetSfxCategory, P_SetMobjState, mobj_t, mobjlisthead,
};
use crate::play::p_sight::P_CheckSight;
use crate::play::p_spec::P_UseSpecialLine;
use crate::play::r_defs::{sector_t, vec3_t};
use crate::play::r_misc::{R_PointToAngle, validcount};
use crate::random::{M_Random, P_Random};

/// From cpp/src/p_local.h
pub const MELEERANGE: f32 = 64.0;

static opposite: [c_int; 9] = [
    DI_WEST,
    DI_SOUTHWEST,
    DI_SOUTH,
    DI_SOUTHEAST,
    DI_EAST,
    DI_NORTHEAST,
    DI_NORTH,
    DI_NORTHWEST,
    DI_NODIR,
];

static diags: [c_int; 4] = [DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST];

/// sqrt(2) / 2: The diagonal speed of creatures
#[allow(clippy::approx_constant)]
const SQ2: f32 = 0.7071067812;

#[unsafe(no_mangle)]
pub static xspeed: [f32; 8] = [1.0, SQ2, 0.0, -SQ2, -1.0, -SQ2, 0.0, SQ2];
#[unsafe(no_mangle)]
pub static yspeed: [f32; 8] = [0.0, SQ2, 1.0, SQ2, 0.0, -SQ2, -1.0, -SQ2];

/// The movement in a direction, also for `DI_NODIR` and the directions after it.
///
/// C++ reads behind the tables for those, so that an object without a target which does
/// not move tried to go north first.  This is bug 45, fixed here: they have no speed.
pub fn direction_speed(dir: c_int) -> (f32, f32) {
    let dir = dir as usize;

    match dir {
        0..8 => (xspeed[dir], yspeed[dir]),
        _ => (0.0, 0.0),
    }
}

// All unsafe functions below have the same condition.  The public ones repeat it.
//
// # Safety
//
// The level must be loaded, and the objects must exist.

//
//  ENEMY THINKING
//
// Enemies are allways spawned
// with targetplayer = -1, threshold = 0
// Most monsters are spawned unaware of all players,
// but some can be made preaware
//

/// Called by P_NoiseAlert.
/// Recursively traverse adjacent sectors,
/// sound blocking lines cut off traversal.
unsafe fn RecursiveSound(sec: *mut sector_t, soundblocks: c_int, player: c_int) {
    // SAFETY: see above
    unsafe {
        // has the sound flooded this sector
        if (*sec).validcount == validcount && (*sec).soundtraversed <= soundblocks + 1 {
            return;
        }

        // wake up all monsters in this sector
        (*sec).validcount = validcount;
        (*sec).soundtraversed = soundblocks + 1;
        (*sec).sound_player = player;

        for i in 0..(*sec).linecount {
            let check = *(*sec).lines.add(i as usize);

            if (*check).flags & MLF_TwoSided == 0 {
                continue;
            }

            // -AJA- 1999/07/19: Gaps are now stored in line_t.
            if (*check).gap_num == 0 {
                continue; // closed door
            }

            // -AJA- 2001/11/11: handle closed Sliding doors
            if !(*check).slide_door.is_null()
                && !(*(*check).slide_door).s.see_through
                && (*check).slider_move.is_null()
            {
                continue;
            }

            let other = if (*check).frontsector == sec {
                (*check).backsector
            } else {
                (*check).frontsector
            };

            if (*check).flags & MLF_SoundBlock != 0 {
                if soundblocks == 0 {
                    RecursiveSound(other, 1, player);
                }
            } else {
                RecursiveSound(other, soundblocks, player);
            }
        }
    }
}

/// # Safety
///
/// The player must have an object in a loaded level.
pub unsafe fn P_NoiseAlert(p: *mut player_t) {
    // SAFETY: see above
    unsafe {
        validcount += 1;

        RecursiveSound((*(*(*p).mo).subsector).sector, 0, (*p).pnum);
    }
}

/// Move in the current direction,
/// returns false if the move is blocked.
///
/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_Move(actor: *mut mobj_t, path: bool) -> bool {
    // SAFETY: see above
    unsafe {
        let orig_pos = vec3_t {
            x: (*actor).x,
            y: (*actor).y,
            z: (*actor).z,
        };

        let tryx;
        let tryy;

        if path {
            tryx = (*actor).x + (*actor).speed * M_Cos((*actor).angle);
            tryy = (*actor).y + (*actor).speed * M_Sin((*actor).angle);
        } else {
            if (*actor).movedir == DI_NODIR {
                return false;
            }

            if !(0..8).contains(&(*actor).movedir) {
                I_Error("Weird actor->movedir!");
            }

            let (dx, dy) = direction_speed((*actor).movedir);
            tryx = (*actor).x + (*actor).speed * dx;
            tryy = (*actor).y + (*actor).speed * dy;
        }

        if !P_TryMove(actor, tryx, tryy) {
            // open any specials
            if (*actor).flags & MF_FLOAT != 0 && floatok {
                // must adjust height
                if (*actor).z < float_destz {
                    (*actor).z += (*(*actor).info).float_speed;
                } else {
                    (*actor).z -= (*(*actor).info).float_speed;
                }

                (*actor).flags |= MF_INFLOAT;
                // FIXME: position interpolation
                return true;
            }

            if P_SpecHitCount() == 0 {
                return false;
            }

            (*actor).movedir = DI_NODIR;

            // -AJA- 1999/09/10: As Lee Killough points out, this is where
            //       monsters can get stuck in doortracks.  We follow Lee's
            //       method: return true 90% of the time if the blocking line
            //       was the one activated, or false 90% of the time if there
            //       was some other line activated.

            let mut any_used = false;
            let mut block_used = false;

            for_each_spechit(|ld| {
                if P_UseSpecialLine(actor, ld, 0, -f32::MAX, f32::MAX) {
                    any_used = true;

                    if ld == blockline {
                        block_used = true;
                    }
                }
            });

            return any_used
                && (if P_Random() < 230 {
                    block_used
                } else {
                    !block_used
                });
        }

        (*actor).flags &= !MF_INFLOAT;

        if (*actor).flags & MF_FLOAT == 0 && (*actor).extendedflags & EF_GRAVFALL == 0 {
            (*actor).z = (*actor).floorz;
        }

        // -AJA- 2008/01/16: position interpolation
        if c_int::from((*(*actor).state).flags) & SFF_Model != 0 || (*actor).flags & MF_FLOAT != 0 {
            (*actor).lerp_num = (*(*actor).state).tics.clamp(2, 10) as i16;
            (*actor).lerp_pos = 1;

            (*actor).lerp_from = orig_pos;
        }

        true
    }
}

/// Attempts to move actor on
/// in its current (ob->moveangle) direction.
/// If blocked by either a wall or an actor
/// returns FALSE
/// If move is either clear or blocked only by a door,
/// returns TRUE and sets...
/// If a door is in the way,
/// an OpenDoor call is made to start it opening.
unsafe fn TryWalk(actor: *mut mobj_t) -> bool {
    // SAFETY: see above
    unsafe {
        if !P_Move(actor, false) {
            return false;
        }

        (*actor).movecount = P_Random() & 15;
        true
    }
}

/// -ACB- 1998/09/06 actor is now an object; different movement choices.
///
/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_NewChaseDir(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let olddir = (*object).movedir;

        // C++ reads behind the table for the directions after DI_NODIR
        let turnaround = opposite.get(olddir as usize).copied().unwrap_or(DI_NODIR);

        //
        // Movement choice: Previously this was calculation to find
        // the distance between object and target: if the object had
        // no target, a fatal error was returned. However it is now
        // possible to have movement without a target. if the object
        // has a target, go for that; else if it has a supporting
        // object aim to go within supporting distance of that; the
        // remaining option is to walk aimlessly: the target destination
        // is always 128 in the old movement direction, think
        // of it like the donkey and the carrot sketch: the donkey will
        // move towards the carrot, but since the carrot is always a
        // set distance away from the donkey, the rather stupid mammal
        // will spend eternity trying to get the carrot and will walk
        // forever.
        //
        // -ACB- 1998/09/06

        let deltax;
        let deltay;

        let target = (*object).target;
        let support = (*object).supportobj;

        if !target.is_null() {
            deltax = (*target).x - (*object).x;
            deltay = (*target).y - (*object).y;
        } else if !support.is_null() {
            // not too close
            deltax = ((*support).x - (*object).x) - ((*support).radius * 4.0);
            deltay = ((*support).y - (*object).y) - ((*support).radius * 4.0);
        } else {
            let (dx, dy) = direction_speed(olddir);
            deltax = 128.0 * dx;
            deltay = 128.0 * dy;
        }

        let mut d1 = if deltax > 10.0 {
            DI_EAST
        } else if deltax < -10.0 {
            DI_WEST
        } else {
            DI_NODIR
        };

        let mut d2 = if deltay < -10.0 {
            DI_SOUTH
        } else if deltay > 10.0 {
            DI_NORTH
        } else {
            DI_NODIR
        };

        // try direct route
        if d1 != DI_NODIR && d2 != DI_NODIR {
            let index = (usize::from(deltay < 0.0) << 1) + usize::from(deltax > 0.0);
            (*object).movedir = diags[index];
            if (*object).movedir != turnaround && TryWalk(object) {
                return;
            }
        }

        // try other directions
        if P_Random() > 200 || deltay.abs() > deltax.abs() {
            std::mem::swap(&mut d1, &mut d2);
        }

        if d1 == turnaround {
            d1 = DI_NODIR;
        }

        if d2 == turnaround {
            d2 = DI_NODIR;
        }

        if d1 != DI_NODIR {
            (*object).movedir = d1;
            if TryWalk(object) {
                // either moved forward or attacked
                return;
            }
        }

        if d2 != DI_NODIR {
            (*object).movedir = d2;

            if TryWalk(object) {
                return;
            }
        }

        // there is no direct path to the player,
        // so pick another direction.
        if olddir != DI_NODIR {
            (*object).movedir = olddir;

            if TryWalk(object) {
                return;
            }
        }

        // randomly determine direction of search
        let forwards = P_Random() & 1 != 0;

        for i in DI_EAST..=DI_SOUTHEAST {
            let tdir = if forwards { i } else { DI_SOUTHEAST - i };

            if tdir != turnaround {
                (*object).movedir = tdir;

                if TryWalk(object) {
                    return;
                }
            }
        }

        if turnaround != DI_NODIR {
            (*object).movedir = turnaround;
            if TryWalk(object) {
                return;
            }
        }

        // cannot move
        (*object).movedir = DI_NODIR;
    }
}

/// Range is angle range on either side of eyes, 90 degrees for normal
/// view, 180 degrees for total sight in all dirs.
///
/// Returns true if a player is targeted.
///
/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_LookForPlayers(actor: *mut mobj_t, range: angle_t) -> bool {
    const COUNT: c_int = MAXPLAYERS as c_int;

    // SAFETY: see above
    unsafe {
        let mut c = 0;
        let stop = ((*actor).lastlook - 1 + COUNT) % COUNT;

        while (*actor).lastlook != stop {
            let player = players[(*actor).lastlook as usize];

            if !player.is_null() {
                SYS_ASSERT!(!(*player).mo.is_null());

                // done looking ?
                if c >= 2 {
                    break;
                }
                c += 1;

                if is_visible_enemy(actor, player, range) {
                    mobj_t::SetTarget(actor, (*player).mo);
                    return true;
                }
            }

            (*actor).lastlook = ((*actor).lastlook + 1) % COUNT;
        }

        false
    }
}

/// Can the object attack this player?  A part of `P_LookForPlayers` in C++.
unsafe fn is_visible_enemy(actor: *mut mobj_t, player: *mut player_t, range: angle_t) -> bool {
    // SAFETY: see above
    unsafe {
        let mo = (*player).mo;

        // dead ?
        if (*player).health <= 0.0 {
            return false;
        }

        // on the same team ?
        if (*actor).side & (*mo).side != 0 {
            return false;
        }

        if range < ANG180 {
            let an = R_PointToAngle((*actor).x, (*actor).y, (*mo).x, (*mo).y)
                .wrapping_sub((*actor).angle);

            if range <= an && an <= range.wrapping_neg() {
                // behind back.
                // if real close, react anyway
                let dist = P_ApproxDistance_2D((*mo).x - (*actor).x, (*mo).y - (*actor).y);

                if dist > MELEERANGE {
                    return false;
                }
            }
        }

        // out of sight ?
        P_CheckSight(actor, mo)
    }
}

//
//   BOSS-BRAIN HANDLING
//

//
// -AJA- Savegames: we assume that the spit-spot objects never
//       disappear, or new ones appear.  After all, they have to be
//       there to be the target of the cubes.  This means we don't
//       need to save anything: the set of shoot-spots will be
//       regenerated after the loadgame when the BrainShooter next
//       tries to shoot a cube.

#[repr(C)]
pub struct shoot_spot_info_t {
    pub number: c_int,

    // FIXME: big troubles if one of these objects disappears.
    pub targets: *mut *mut mobj_t,
}

#[unsafe(no_mangle)]
pub static mut brain_spots: shoot_spot_info_t = shoot_spot_info_t {
    number: -1,
    targets: ptr::null_mut(),
};

/// # Safety
///
/// The level must be loaded, and the definition must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_LookForShootSpots(spot_type: *const mobjtype_c) {
    // SAFETY: see above
    unsafe {
        let mut targets = Vec::new();

        let mut cur = mobjlisthead;
        while !cur.is_null() {
            if ptr::eq((*cur).info, spot_type) {
                targets.push(cur);
            }
            cur = (*cur).next;
        }

        brain_spots.number = targets.len() as c_int;

        if targets.is_empty() {
            let name = (*spot_type).name.data;
            let name = if name.is_null() { c"".as_ptr() } else { name };
            warn!(
                "No [{}] objects found for BossBrain shooter.",
                CStr::from_ptr(name).to_string_lossy()
            );
            return;
        }

        // create the spots
        brain_spots.targets = Box::into_raw(targets.into_boxed_slice()).cast();
    }
}

/// # Safety
///
/// Nothing may use the spots at the same time.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_FreeShootSpots() {
    // SAFETY: see above
    unsafe {
        if brain_spots.number < 0 {
            return;
        }

        if !brain_spots.targets.is_null() {
            drop(Box::from_raw(ptr::slice_from_raw_parts_mut(
                brain_spots.targets,
                brain_spots.number as usize,
            )));
        }

        brain_spots.number = -1;
        brain_spots.targets = ptr::null_mut();
    }
}

unsafe fn SpawnDeathMissile(source: *mut mobj_t, x: f32, y: f32, z: f32) {
    // SAFETY: see above
    unsafe {
        let info = bridge_mobjtype(c"BRAIN_DEATH_MISSILE".as_ptr());

        let th = P_MobjCreateObject(x, y, z, info);
        if !(*(*th).info).seesound.is_null() {
            S_StartFX(
                (*(*th).info).seesound,
                P_MobjGetSfxCategory(th),
                th.cast(),
                0,
            );
        }

        mobj_t::SetRealSource(th, source);

        (*th).mom.x = (x - (*source).x) / 50.0;
        (*th).mom.y = -0.25;
        (*th).mom.z = (z - (*source).z) / 50.0;

        (*th).tics -= M_Random() & 7;

        if (*th).tics < 1 {
            (*th).tics = 1;
        }
    }
}

/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActBrainScream(bossbrain: *mut mobj_t) {
    // The brain and his pain...

    // SAFETY: see above
    unsafe {
        let min_x = (*bossbrain).x - 280.0;
        let max_x = (*bossbrain).x + 280.0;

        let mut x = min_x;
        while x < max_x {
            let y = (*bossbrain).y - 320.0;
            let z = (*bossbrain).z + (P_Random() as f32 - 180.0) * 2.0;

            SpawnDeathMissile(bossbrain, x, y, z);

            x += 4.0;
        }

        let sound = (*(*bossbrain).info).deathsound;
        if !sound.is_null() {
            S_StartFX(sound, P_MobjGetSfxCategory(bossbrain), bossbrain.cast(), 0);
        }
    }
}

/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActBrainMissileExplode(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let source = (*mo).source;

        if source.is_null() {
            return;
        }

        let x = (*source).x + (P_Random() as f32 - 128.0) * 4.0;
        let y = (*source).y - 320.0;
        let z = (*source).z + (P_Random() as f32 - 180.0) * 2.0;

        SpawnDeathMissile(source, x, y, z);
    }
}

/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActBrainDie(_bossbrain: *mut mobj_t) {
    // SAFETY: see above
    unsafe { G_ExitLevel(TICRATE) }
}

/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActBrainSpit(shooter: *mut mobj_t) {
    static easy: AtomicBool = AtomicBool::new(false);

    // when skill is easy, only fire every second cube.

    let fires = !easy.fetch_xor(true, Ordering::Relaxed);

    // SAFETY: see above
    unsafe {
        if gameskill <= sk_easy && !fires {
            return;
        }

        // shoot out a cube
        P_ActRangeAttack(shooter);
    }
}

/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActCubeSpawn(cube: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let targ = (*cube).target;

        // -AJA- 2007/07/28: workaround for DeHackEd patches using S_SPAWNFIRE
        if targ.is_null()
            || (*cube).currentattack.is_null()
            || (*(*cube).currentattack).attackstyle != ATK_SHOOTTOSPOT
        {
            return;
        }

        // Randomly select monster to spawn.
        // Probability distribution (kind of :)),
        // decreasing likelihood.
        let name = match P_Random() {
            ..50 => c"IMP",
            ..90 => c"DEMON",
            ..120 => c"SPECTRE",
            ..130 => c"PAIN_ELEMENTAL",
            ..160 => c"CACODEMON",
            ..162 => c"ARCHVILE",
            ..172 => c"REVENANT",
            ..192 => c"ARACHNOTRON",
            ..222 => c"MANCUBUS",
            ..246 => c"HELL_KNIGHT",
            _ => c"BARON_OF_HELL",
        };

        let newmobj = P_MobjCreateObject(
            (*targ).x,
            (*targ).y,
            (*targ).z,
            bridge_mobjtype(name.as_ptr()),
        );

        if P_LookForPlayers(newmobj, ANG180) {
            let info = (*newmobj).info;

            if (*info).chase_state != S_NULL {
                P_SetMobjState(newmobj, (*info).chase_state);
            } else {
                P_SetMobjState(newmobj, (*info).spawn_state);
            }
        }

        // telefrag anything in this spot
        P_TeleportMove(newmobj, (*newmobj).x, (*newmobj).y, (*newmobj).z);
    }
}

/// # Safety
///
/// The object must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActPlayerScream(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let mut sound = (*(*mo).info).deathsound;

        if (*mo).health < -50.0 && crate::w_wad::W_CheckNumForName2(c"DSPDIEHI".as_ptr()) >= 0 {
            // if the player dies and unclipped health is < -50%...

            sound = bridge_sfx(c"PDIEHI".as_ptr());
        }

        S_StartFX(sound, P_MobjGetSfxCategory(mo), mo.cast(), 0);
    }
}
