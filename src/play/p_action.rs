//! EDGE Play Simulation Action routines
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_action.cc`.
//!
//! Notes:
//!  All Procedures here are never called directly, except possibly
//!  by another P_Act* Routine. Otherwise the procedure is called
//!  by referencing an code pointer from the states[] table. The only
//!  exception to these rules are P_ActMissileContact and
//!  P_SlammedIntoObject that requiring "acting" on the part
//!  of an obj.
//!
//! This file was created for all action code by DDF.
//!
//! -KM- 1998/09/27 Added sounds.ddf capability
//! -KM- 1998/12/21 New smooth visibility.
//! -AJA- 1999/07/21: Replaced some non-critical P_Randoms with M_Random.
//! -AJA- 1999/08/08: Replaced some P_Random()-P_Random() stuff.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr;
use std::sync::atomic::{AtomicI32, Ordering};

use log::debug;

use crate::bridge::I_Error;
use crate::m_math::{M_ATan, M_Cos, M_Sin, M_Tan, angle_t};
use crate::play::SYS_ASSERT;
use crate::play::constants::{
    ANG45, ANG90, ANG180, ANG270, CF_GODMODE, DI_EVASIVE, DI_FASTTURN, DI_NODIR, DI_SLOWTURN,
    DI_WALKING, FX_Boss, INVISIBLE, PST_LIVE, S_NULL, SNCAT_Player, SNCAT_Weapon, TICRATE, VISIBLE,
};
use crate::play::cpp::{
    M_WarnError, S_StartFX, S_StopFX, bridge_aggression,
    bridge_mobj_strref, bridge_mobjtype, level_flags, players, states,
    strict_errors,
};
use crate::play::ddf::attack::{
    AF_AngledSpawn, AF_FaceTarget, AF_ForceAim, AF_KillFailedSpawn, AF_NeedSight, AF_NoTarget,
    AF_Player, AF_PrestepSpawn, AF_TraceSmoke, ATK_CLOSECOMBAT, ATK_PROJECTILE, ATK_RANDOMSPREAD,
    ATK_SHOOTTOSPOT, ATK_SHOT, ATK_SKULLFLY, ATK_SMARTPROJECTILE, ATK_SPAWNER, ATK_SPRAY,
    ATK_SPREADER, ATK_TRACKER, ATK_TRIPLESPAWNER, atkdef_c,
};
use crate::play::ddf::line::line_Any;
use crate::play::ddf::sfx_t;
use crate::play::ddf::states::act_become_info_t;
use crate::play::ddf::thing::{
    DLITE_None, EF_ALWAYSLOUD, EF_DISLOYALTYPE, EF_FIRSTCHECK, EF_JUSTBOUNCED, EF_LESSVIS,
    EF_MONSTER, EF_OWNATTACKHURTS, EF_TRIGGERHAPPY, EF_TUNNEL, HF_INVULNERABLE,
    HF_QUADRATIC_COMPAT, HF_SIDEGHOST, HF_SIDEIMMUNE, HF_ULTRALOYAL, MF_AMBUSH, MF_DROPPED,
    MF_FUZZY, MF_JUSTATTACKED, MF_JUSTHIT, MF_NOCLIP, MF_SHOOTABLE, MF_SKULLFLY, MF_SOLID,
    MF_STEALTH, MF_TOUCHY, PW_Berserk, PW_Invulnerable, PW_Jetpack, damage_c, mobjtype_c,
};
use crate::play::e_player::MAXPLAYERS;
use crate::play::p_blockmap::{
    BLOCKMAP_GET_X, P_ChangeThingPosition, P_SetThingPosition, P_UnsetThingPosition, bmap_height,
    bmap_things, bmap_width,
};
use crate::play::p_enemy::{
    MELEERANGE, P_LookForPlayers, P_LookForShootSpots, P_Move, P_NewChaseDir, brain_spots,
};
use crate::play::p_inter::{P_DamageMobj, P_KillMobj, P_ThrustMobj};
use crate::play::p_local::{DAMAGE_COMPUTE, USE_Z_RANGE};
use crate::play::p_map::{
    MISSILERANGE, P_AimLineAttack, P_LineAttack, P_MapCheckBlockingLine, P_MapFindCorpse,
    P_MapTargetAutoAim, P_RadiusAttack, P_TargetTheory, P_TryMove,
};
use crate::play::p_maputl::{P_ApproxDistance_2D, P_ApproxSlope};
use crate::play::p_mobj::{
    MO_MIDZ, P_MobjCreateObject, P_MobjExplodeMissile, P_MobjFindLabel, P_MobjGetSfxCategory,
    P_RemoveMobj, P_SetMobjDirAndSpeed, P_SetMobjState, P_SetMobjStateDeferred, mobj_t,
    mobjlisthead,
};
use crate::play::p_sight::P_CheckSight;
use crate::play::p_spec::P_RemoteActivation;
use crate::play::r_defs::vec3_t;
use crate::play::r_misc::{R_PointToAngle, R_PointToDist};
use crate::play::rad_trig::{RAD_CheckReachedTrigger, RAD_EnableByTag};
use crate::random::{M_Random, P_Random, P_RandomNegPos, P_RandomTest};

// From cpp/ddf/types.h and thing.h

const ANGLEBITS: c_int = 32;
const ANG1: angle_t = 0x00B6_0B61;
const ANG315: angle_t = 0xe000_0000;
const ANG_MAX: angle_t = 0xffff_ffff;

const BITSET_EMPTY: c_int = 0;

/// From cpp/src/p_mobj.h
const STOPSPEED: f32 = 0.07;

/// From cpp/src/e_player.h
const PLAYER_STOPSPEED: f32 = 1.0;

// All unsafe functions below have the same condition.  The public ones repeat it.
//
// # Safety
//
// The level must be loaded, and the objects must exist.  The parameter of an action
// must have the type which the action expects: DDF makes sure of this.

/// A macro in C++.
fn ANG_2_FLOAT(a: angle_t) -> f32 {
    a as f32 * 360.0 / 4294967296.0
}

/// A macro in C++.
fn DLIT_COMPAT_RAD(x: f32) -> f32 {
    10.0 * x.sqrt()
}

/// The parameter of the current state, or null.
unsafe fn action_par<T>(mo: *const mobj_t) -> *mut T {
    // SAFETY: see above
    unsafe {
        if (*mo).state.is_null() {
            ptr::null_mut()
        } else {
            (*(*mo).state).action_par.cast()
        }
    }
}

/// For messages.
unsafe fn type_name(info: *const mobjtype_c) -> String {
    // SAFETY: see above
    unsafe { text((*info).name.data) }
}

/// For messages.
unsafe fn text(s: *const c_char) -> String {
    // SAFETY: see above
    unsafe {
        if s.is_null() {
            String::new()
        } else {
            CStr::from_ptr(s).to_string_lossy().into_owned()
        }
    }
}

/// Plays a sound at an object.
unsafe fn start_sound(mo: *mut mobj_t, sound: *mut sfx_t, flags: c_int) {
    // SAFETY: see above
    unsafe {
        S_StartFX(sound, P_MobjGetSfxCategory(mo), mo.cast(), flags);
    }
}

unsafe fn AttackSfxCat(mo: *const mobj_t) -> c_int {
    // SAFETY: see above
    unsafe {
        let category = P_MobjGetSfxCategory(mo);

        if category == SNCAT_Player {
            SNCAT_Weapon
        } else {
            category
        }
    }
}

unsafe fn SfxFlags(info: *const mobjtype_c) -> c_int {
    // SAFETY: see above
    unsafe {
        if (*info).extendedflags & EF_ALWAYSLOUD != 0 {
            FX_Boss
        } else {
            0
        }
    }
}

//-----------------------------------------
//--------------MISCELLANOUS---------------
//-----------------------------------------

/// Allows things to also activate linetypes, bringing them into the
/// fold with radius triggers, which can also do it.  There's only two
/// parameters needed: linetype number & tag number, which are stored
/// in the state's `action_par' field as a pointer to two integers.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActActivateLineType(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let values: *const c_int = action_par(mo);

        if values.is_null() {
            return;
        }

        // Note the null here: this prevents the activation from failing
        // because the object isn't a PLAYER, for example.
        P_RemoteActivation(ptr::null_mut(), *values, *values.add(1), 0, line_Any);
    }
}

/// Allows things to enable or disable radius triggers (by tag number),
/// like linetypes can do already.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActEnableRadTrig(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let value: *const c_int = action_par(mo);

        if !value.is_null() {
            RAD_EnableByTag(mo, *value, false);
        }
    }
}

/// See [`P_ActEnableRadTrig`].
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActDisableRadTrig(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let value: *const c_int = action_par(mo);

        if !value.is_null() {
            RAD_EnableByTag(mo, *value, true);
        }
    }
}

/// Looks for targets: used in the same way as enemy things look
/// for players
///
/// TODO: Write a decent procedure.
/// -KM- 1999/01/31 Added sides. Still has to search every mobj on the
///  map to find a target.  There must be a better way...
/// -AJA- 2004/04/28: Rewritten. Mobjs on same side are never targeted.
///
/// NOTE: a better way might be: do a mini "BSP render", use a small 1D
///       occlusion buffer (e.g. 64 bits).
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActLookForTargets(we: *mut mobj_t) -> bool {
    // SAFETY: see above
    unsafe {
        // Optimisation: nobody to support when side is zero
        if (*we).side == 0 {
            return P_LookForPlayers(we, (*(*we).info).sight_angle);
        }

        let mut next = mobjlisthead;

        while !next.is_null() {
            let mut them = next;
            next = (*them).next;

            if them == we {
                continue;
            }

            let same_side = (*them).side & (*we).side != 0;

            // only target monsters or players (not barrels)
            if (*them).extendedflags & EF_MONSTER == 0 && (*them).player.is_null() {
                continue;
            }

            if (*them).flags & MF_SHOOTABLE == 0 {
                continue;
            }

            if same_side && (*we).supportobj.is_null() && (*them).supportobj != we {
                if !(*them).supportobj.is_null() && P_CheckSight(we, (*them).supportobj) {
                    them = (*them).supportobj;
                } else if !P_CheckSight(we, them) {
                    continue; // OK since same side
                }

                mobj_t::SetSupportObj(we, them);
                if (*(*we).info).meander_state != S_NULL {
                    P_SetMobjStateDeferred(we, (*(*we).info).meander_state, 0);
                }
                return true;
            }

            if same_side {
                continue;
            }

            // if (them == we->supportobj || we == them->supportobj ||
            //  (them->supportobj && them->supportobj == we->supportobj))
            //  continue;

            if (*we).info == (*them).info && (*we).extendedflags & EF_DISLOYALTYPE == 0 {
                continue;
            }

            // -AJA- IDEALLY: use this to prioritize possible targets.
            // if (! (them->target &&
            //    (them->target == we || them->target == we->supportobj)))
            //  continue;

            if P_CheckSight(we, them) {
                mobj_t::SetTarget(we, them);
                if (*(*we).info).chase_state != S_NULL {
                    P_SetMobjStateDeferred(we, (*(*we).info).chase_state, 0);
                }
                return true;
            }
        }

        false
    }
}

/// This is based on P_CheckMeleeRange, except that it relys upon
/// info from the objects close combat attack, the original code
/// used a set value for all objects which was MELEERANGE + 20,
/// this code allows different melee ranges for different objects.
///
/// -ACB- 1998/08/15
/// -KM- 1998/11/25 Added attack parameter.
unsafe fn DecideMeleeAttack(object: *mut mobj_t, attack: *const atkdef_c) -> bool {
    // SAFETY: see above
    unsafe {
        let target = (*object).target;

        if target.is_null() {
            return false;
        }

        let mut distance =
            P_ApproxDistance_2D((*target).x - (*object).x, (*target).y - (*object).y);

        if level_flags.true3dgameplay {
            distance = P_ApproxDistance_2D((*target).z - (*object).z, distance);
        }

        let mut meleedist = if attack.is_null() {
            MELEERANGE
        } else {
            (*attack).range
        };
        meleedist += (*target).radius - 20.0; // Check the thing's actual radius

        if distance >= meleedist {
            return false;
        }

        P_CheckSight(object, target)
    }
}

/// This is based on P_CheckMissileRange, contrary the name it does more
/// than check the missile range, it makes a decision of whether or not an
/// attack should be made or not depending on the object with the option
/// to attack. A return of false is mandatory if the object cannot see its
/// target (makes sense, doesn't it?), after this the distance is calculated,
/// it will eventually be check to see if it is greater than a number from
/// the Random Number Generator; if so the procedure returns true. Essentially
/// the closer the object is to its target, the more chance an attack will
/// be made (another logical decision).
///
/// -ACB- 1998/08/15
unsafe fn DecideRangeAttack(object: *mut mobj_t) -> bool {
    // SAFETY: see above
    unsafe {
        let target = (*object).target;
        let info = (*object).info;
        let attack = (*info).rangeattack;

        // cannot evaluate range with no attack range
        if target.is_null() || attack.is_null() {
            return false;
        }

        // Just been hit (and have felt pain), so in true tit-for-tat
        // style, the object - without regard to anything else - hits back.
        if (*object).flags & MF_JUSTHIT != 0 {
            if !P_CheckSight(object, target) {
                return false;
            }

            (*object).flags &= !MF_JUSTHIT;
            return true;
        }

        // Bit slow on the up-take: the object hasn't had time to
        // react his target.
        if (*object).reactiontime != 0 {
            return false;
        }

        // Get the distance, a basis for our decision making from now on
        let mut distance =
            P_ApproxDistance_2D((*object).x - (*target).x, (*object).y - (*target).y);

        // If no close-combat attack, increase the chance of a missile attack
        if (*info).melee_state == S_NULL {
            distance -= 192.0;
        } else {
            distance -= 64.0;
        }

        // Object is too far away to attack?
        if (*attack).range != 0.0 && distance >= (*attack).range {
            return false;
        }

        // Object is too close to target
        if (*attack).tooclose != 0 && (*attack).tooclose as f32 >= distance {
            return false;
        }

        // Object likes to fire? if so, double the chance of it happening
        if (*object).extendedflags & EF_TRIGGERHAPPY != 0 {
            distance /= 2.0;
        }

        // The chance in the object is one given that the attack will happen, so
        // we inverse the result (since its one in 255) to get the chance that
        // the attack will not happen.
        let mut chance = 1.0 - (*info).minatkchance;
        chance = (distance / 255.0).min(chance);

        // now after modifing distance where applicable, we get the random number and
        // check if it is less than distance, if so no attack is made.
        if P_RandomTest(chance) {
            return false;
        }

        P_CheckSight(object, target)
    }
}

/// Look at the prey......
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActFaceTarget(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let target = (*object).target;

        if target.is_null() {
            return;
        }

        if (*object).flags & MF_STEALTH != 0 {
            (*object).vis_target = VISIBLE;
        }

        (*object).flags &= !MF_AMBUSH;

        let mut angle = R_PointToAngle((*object).x, (*object).y, (*target).x, (*target).y);
        let mut vertangle = (*object).vertangle;

        let dist = R_PointToDist((*object).x, (*object).y, (*target).x, (*target).y);

        if dist >= 0.1 {
            let dz = MO_MIDZ(target) - MO_MIDZ(object);

            vertangle = M_ATan(dz / dist);
        }

        if (*target).flags & MF_FUZZY != 0 {
            angle = angle.wrapping_add((P_RandomNegPos() << (ANGLEBITS - 11)) as angle_t);
            vertangle = vertangle.wrapping_add(M_ATan(P_RandomNegPos() as f32 / 1024.0));
        }

        if (*target).visibility < VISIBLE {
            let amount = VISIBLE - (*target).visibility;

            // C++ converts a negative number to a signed one first
            let turn = (P_RandomNegPos() * (ANGLEBITS - 12)) as f32 * amount;
            angle = angle.wrapping_add(turn as i64 as angle_t);
            vertangle = vertangle.wrapping_add(M_ATan(P_RandomNegPos() as f32 * amount / 2048.0));
        }

        // don't look up/down too far...
        if vertangle < ANG180 && vertangle > ANG45 {
            vertangle = ANG45;
        }

        if (ANG180..ANG315).contains(&vertangle) {
            vertangle = ANG315;
        }

        (*object).angle = angle;
        (*object).vertangle = vertangle;
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMakeIntoCorpse(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Gives the effect of the object being a corpse....

        if (*mo).flags & MF_STEALTH != 0 {
            (*mo).vis_target = VISIBLE; // dead and very visible
        }

        // object is on ground, it can be walked over
        (*mo).flags &= !MF_SOLID;

        (*mo).tag = 0;
    }
}

unsafe fn P_BringCorpseToLife(corpse: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Bring a corpse back to life (the opposite of the above routine).
        // Handles players too !

        let info = (*corpse).info;

        (*corpse).flags = (*info).flags;
        (*corpse).health = (*info).spawnhealth;
        (*corpse).radius = (*info).radius;
        (*corpse).height = (*info).height;
        (*corpse).extendedflags = (*info).extendedflags;
        (*corpse).hyperflags = (*info).hyperflags;
        (*corpse).vis_target = (*info).translucency;
        (*corpse).tag = (*corpse).spawnpoint.tag;

        let player = (*corpse).player;
        if !player.is_null() {
            (*player).playerstate = PST_LIVE;
            (*player).health = (*corpse).health;
            (*player).std_viewheight = (*corpse).height * (*info).viewheight;
        }

        if !(*info).overkill_sound.is_null() {
            start_sound(corpse, (*info).overkill_sound, 0);
        }

        if (*info).raise_state != S_NULL {
            P_SetMobjState(corpse, (*info).raise_state);
        } else if (*info).meander_state != S_NULL {
            P_SetMobjState(corpse, (*info).meander_state);
        } else if (*info).idle_state != S_NULL {
            P_SetMobjState(corpse, (*info).idle_state);
        } else {
            I_Error(&format!(
                "Object {} has no RESURRECT states.\n",
                type_name(info)
            ));
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActResetSpreadCount(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Resets the spreader count for fixed-order spreaders, normally used
        // at the beginning of a set of missile states to ensure that an object
        // fires in the same object each time.

        (*mo).spreadcount = 0;
    }
}

//-------------------------------------------------------------------
//-------------------VISIBILITY HANDLING ROUTINES--------------------
//-------------------------------------------------------------------

/// The parameter of the action from 0 to 1, or `default` if there is none.
unsafe fn trans_value(mo: *const mobj_t, default: f32) -> f32 {
    // SAFETY: see above
    unsafe {
        let value: *const f32 = action_par(mo);

        if value.is_null() {
            default
        } else {
            (*value).clamp(0.0, 1.0)
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTransSet(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let value = trans_value(mo, VISIBLE);

        (*mo).vis_target = value;
        (*mo).visibility = value;
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTransFade(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*mo).vis_target = trans_value(mo, INVISIBLE);
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTransLess(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*mo).vis_target -= trans_value(mo, 0.05);

        if (*mo).vis_target < INVISIBLE {
            (*mo).vis_target = INVISIBLE;
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTransMore(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*mo).vis_target += trans_value(mo, 0.05);

        if (*mo).vis_target > VISIBLE {
            (*mo).vis_target = VISIBLE;
        }
    }
}

/// Alters the translucency of an item, EF_LESSVIS is used
/// internally to tell the object if it should be getting
/// more visible or less visible; EF_LESSVIS is set when an
/// object is to get less visible (because it has become
/// to a level of lowest translucency) and the flag is unset
/// if the object has become as highly translucent as possible.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTransAlternate(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let value = trans_value(object, 0.05);

        if (*object).extendedflags & EF_LESSVIS != 0 {
            (*object).vis_target -= value;
            if (*object).vis_target <= INVISIBLE {
                (*object).vis_target = INVISIBLE;
                (*object).extendedflags &= !EF_LESSVIS;
            }
        } else {
            (*object).vis_target += value;
            if (*object).vis_target >= VISIBLE {
                (*object).vis_target = VISIBLE;
                (*object).extendedflags |= EF_LESSVIS;
            }
        }
    }
}

/// The radius of a light, for things which use the old formula.
unsafe fn light_radius(mo: *const mobj_t, radius: f32) -> f32 {
    // SAFETY: see above
    unsafe {
        if (*(*mo).info).hyperflags & HF_QUADRATIC_COMPAT != 0 {
            DLIT_COMPAT_RAD(radius)
        } else {
            radius
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActDLightSet(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let par: *const c_int = action_par(mo);

        if !par.is_null() {
            (*mo).dlight.r = light_radius(mo, (*par as f32).max(0.0));
            (*mo).dlight.target = (*mo).dlight.r;
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActDLightFade(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let par: *const c_int = action_par(mo);

        if !par.is_null() {
            (*mo).dlight.target = light_radius(mo, (*par as f32).max(0.0));
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActDLightRandom(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let par: *const c_int = action_par(mo);

        if !par.is_null() {
            let low = *par;
            let high = *par.add(1);

            // Note: using M_Random so that gameplay is unaffected
            let qty = low as f32 + ((high - low) * M_Random()) as f32 / 255.0;
            let qty = light_radius(mo, qty);

            // not `max`, which is different for a negative radius with the old formula
            (*mo).dlight.r = if 0.0 > qty { 0.0 } else { qty };
            (*mo).dlight.target = (*mo).dlight.r;
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActDLightColour(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let par: *const u32 = action_par(mo);

        if !par.is_null() {
            (*mo).dlight.color = *par;
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActSetSkin(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let par: *const c_int = action_par(mo);

        if !par.is_null() {
            let skin = *par;

            if !(0..=9).contains(&skin) {
                I_Error(&format!(
                    "Thing [{}]: Bad skin number {skin} in SET_SKIN action.\n",
                    type_name((*mo).info)
                ));
            }

            (*mo).model_skin = skin;
        }
    }
}

//-------------------------------------------------------------------
//------------------- MOVEMENT ROUTINES -----------------------------
//-------------------------------------------------------------------

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActFaceDir(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let par: *const angle_t = action_par(mo);

        (*mo).angle = if par.is_null() { 0 } else { *par };
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTurnDir(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let par: *const angle_t = action_par(mo);
        let turn = if par.is_null() { ANG180 } else { *par };

        (*mo).angle = (*mo).angle.wrapping_add(turn);
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTurnRandom(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let par: *const angle_t = action_par(mo);
        let mut turn = if par.is_null() {
            359
        } else {
            ANG_2_FLOAT(*par) as c_int
        };

        turn = turn * P_Random() / 90; // 10 bits of angle

        // In C++, this and a negative number are two cases with the same result
        (*mo).angle = (*mo)
            .angle
            .wrapping_add((turn << (ANGLEBITS - 10)) as angle_t);
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMlookFace(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let par: *const f32 = action_par(mo);

        (*mo).vertangle = if par.is_null() { 0 } else { M_ATan(*par) };
    }
}

/// As in C++, this does not add the angle to the current one, see bug 48.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMlookTurn(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let par: *const f32 = action_par(mo);

        if !par.is_null() {
            (*mo).vertangle = M_ATan(*par);
        }
    }
}

/// Adds the parameter of the action to the speed in this direction.
unsafe fn push(mo: *mut mobj_t, angle: angle_t) {
    // SAFETY: see above
    unsafe {
        let amount: *const f32 = action_par(mo);

        if !amount.is_null() {
            let dx = M_Cos(angle);
            let dy = M_Sin(angle);

            (*mo).mom.x += dx * *amount;
            (*mo).mom.y += dy * *amount;
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMoveFwd(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        push(mo, (*mo).angle);
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMoveRight(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        push(mo, (*mo).angle.wrapping_sub(ANG90));
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMoveUp(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let amount: *const f32 = action_par(mo);

        if !amount.is_null() {
            (*mo).mom.z += *amount;
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActStopMoving(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*mo).mom = vec3_t {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
    }
}

//-------------------------------------------------------------------
//-------------------SOUND CAUSING ROUTINES--------------------------
//-------------------------------------------------------------------

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActPlaySound(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Generate an arbitrary sound.

        let sound: *mut sfx_t = action_par(mo);

        if sound.is_null() {
            M_WarnError(
                c"P_ActPlaySound: missing sound name in %s.\n".as_ptr(),
                (*(*mo).info).name.data,
            );
            return;
        }

        start_sound(mo, sound, 0);
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActKillSound(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Kill any current sounds from this thing.

        S_StopFX(mo.cast());
    }
}

/// Plays a sound of the definition, or writes to the debug file that there is none.
unsafe fn start_own_sound(mo: *mut mobj_t, sound: *mut sfx_t, flags: c_int, kind: &str) {
    // SAFETY: see above
    unsafe {
        if sound.is_null() {
            debug!("{} has no {kind} sound", type_name((*mo).info));
        } else {
            start_sound(mo, sound, flags);
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMakeAmbientSound(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Just a sound generating procedure that cause the sound ref
        // in seesound to be generated.

        start_own_sound(mo, (*(*mo).info).seesound, 0, "ambient");
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMakeAmbientSoundRandom(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Give a small "random" chance that this object will make its
        // ambient sound. Currently this is a set value of 50, however
        // the code that drives this, should allow for the user to set
        // the value, note for further DDF Development.

        let sound = (*(*mo).info).seesound;

        if sound.is_null() || M_Random() < 50 {
            start_own_sound(mo, sound, 0, "ambient");
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMakeActiveSound(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Just a sound generating procedure that cause the sound ref
        // in activesound to be generated.
        //
        // -KM- 1999/01/31

        start_own_sound(mo, (*(*mo).info).activesound, 0, "ambient");
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMakeDyingSound(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // This procedure is like everyother sound generating
        // procedure with the exception that if the object is
        // a boss (EF_ALWAYSLOUD extended flag) then the sound is
        // generated at full volume (source = NULL).

        start_own_sound(mo, (*(*mo).info).deathsound, SfxFlags((*mo).info), "death");
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMakePainSound(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Ow!! it hurts!

        start_own_sound(mo, (*(*mo).info).painsound, SfxFlags((*mo).info), "pain");
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMakeOverKillSound(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        start_own_sound(
            mo,
            (*(*mo).info).overkill_sound,
            SfxFlags((*mo).info),
            "overkill",
        );
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMakeCloseAttemptSound(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Attempting close combat sound

        let attack = (*(*mo).info).closecombat;

        if attack.is_null() {
            I_Error(&format!(
                "Object [{}] used CLOSEATTEMPTSND action, but has no CLOSE_ATTACK\n",
                type_name((*mo).info)
            ));
        }

        start_own_sound(mo, (*attack).initsound, 0, "close combat attempt");
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMakeRangeAttemptSound(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Attempting range attack sound

        let attack = (*(*mo).info).rangeattack;

        if attack.is_null() {
            I_Error(&format!(
                "Object [{}] used RANGEATTEMPTSND action, but has no RANGE_ATTACK\n",
                type_name((*mo).info)
            ));
        }

        start_own_sound(mo, (*attack).initsound, 0, "range attack attempt");
    }
}

//-------------------------------------------------------------------
//-------------------EXPLOSION DAMAGE ROUTINES-----------------------
//-------------------------------------------------------------------

/// The radius attack at `spot`, with the damage of its definition.  The radius is from
/// the definition of `object`.
unsafe fn explode(spot: *mut mobj_t, source: *mut mobj_t, object: *const mobj_t, thrust: bool) {
    // SAFETY: see above
    unsafe {
        let damtype = &raw const (*(*spot).info).explode_damage;
        let damage = DAMAGE_COMPUTE(damtype);

        // -AJA- 2004/09/27: new EXPLODE_RADIUS command (overrides normal calc)
        let mut radius = (*(*object).info).explode_radius;
        if radius == 0.0 {
            radius = damage;
        }

        P_RadiusAttack(spot, source, radius, damage, damtype, thrust);
    }
}

/// Radius Attack damage set by info->damage. Used for the original Barrels
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActDamageExplosion(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        explode(object, (*object).source, object, false);
    }
}

/// Thrust set by info->damage.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActThrust(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        explode(object, (*object).source, object, true);
    }
}

//-------------------------------------------------------------------
//-------------------MISSILE HANDLING ROUTINES-----------------------
//-------------------------------------------------------------------

/// The object blows up, like a missile.
///
/// -AJA- 1999/08/21: Replaced P_ActExplodeMissile (which was identical
///       to p_mobj's P_ExplodeMissile) with this.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActExplode(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        P_MobjExplodeMissile(object);
    }
}

/// This procedure handles a newly spawned missile, it moved
/// by half the amount of momentum and then checked to see
/// if the move is possible, if not the projectile is
/// exploded. Also the number of initial tics on its
/// current state is taken away from by a random number
/// between 0 and 3, although the number of tics will never
/// go below 1.
///
/// -ACB- 1998/08/04
///
/// -AJA- 1999/08/22: Fixed a bug that occasionally caused the game to
///       go into an infinite loop.  NOTE WELL: don't fiddle with the
///       object's x & y directly, use P_TryMove instead, or
///       P_ChangeThingPosition.
unsafe fn CheckMissileSpawn(projectile: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*projectile).tics -= P_Random() & 3;

        if (*projectile).tics < 1 {
            (*projectile).tics = 1;
        }

        (*projectile).z += (*projectile).mom.z / 2.0;

        if !P_TryMove(
            projectile,
            (*projectile).x + (*projectile).mom.x / 2.0,
            (*projectile).y + (*projectile).mom.y / 2.0,
        ) {
            P_MobjExplodeMissile(projectile);
        }
    }
}

/// Changes the angle and slope of an attack which is not accurate.
unsafe fn add_inaccuracy(
    source: *const mobj_t,
    attack: *const atkdef_c,
    mut angle: angle_t,
    mut slope: f32,
) -> (angle_t, f32) {
    // SAFETY: see above
    unsafe {
        // is the attack not accurate?
        if (*source).player.is_null() || (*(*source).player).refire > 0 {
            if (*attack).accuracy_angle > 0 {
                angle = angle.wrapping_add(
                    ((*attack).accuracy_angle >> 8).wrapping_mul(P_RandomNegPos() as angle_t),
                );
            }

            if (*attack).accuracy_slope > 0.0 {
                slope += (*attack).accuracy_slope * (P_RandomNegPos() as f32 / 255.0);
            }
        }

        (angle, slope)
    }
}

/// `LaunchProjectile` in C++.
///
/// This procedure launches a project the direction of the target mobj.
/// * source - the source of the projectile
/// * target - the target of the projectile
/// * type   - the mobj type of the projectile
///
/// For all sense and purposes it is possible for the target to be a dummy
/// mobj, just to act as a carrier for a set of target co-ordinates.
///
/// Missiles can be spawned at different locations on and around
/// the mobj. Traditionally an mobj would fire a projectile
/// at a height of 32 from the centerpoint of that
/// mobj, this was true for all creatures from the Cyberdemon to
/// the Imp. The currentattack holds the height and x & y
/// offsets that dictates the spawning location of a projectile.
///
/// Traditionally: Height   = 4*8
///                x-offset = 0
///                y-offset = 0
///
/// The exception to this rule is the revenant, which did increase
/// its z value by 16 before firing: This was a hack
/// to launch a missile at a height of 48. The revenants
/// height was reduced to normal after firing, this new code
/// makes that an unnecesary procedure.
///
/// projx, projy & projz are the projectiles spawn location
///
/// NOTE: may return null.
unsafe fn DoLaunchProjectile(
    source: *mut mobj_t,
    tx: f32,
    ty: f32,
    mut tz: f32,
    target: *mut mobj_t,
    r#type: *const mobjtype_c,
) -> *mut mobj_t {
    // SAFETY: see above
    unsafe {
        let attack = (*source).currentattack;

        if attack.is_null() {
            return ptr::null_mut();
        }

        // -AJA- projz now handles crouching
        let mut projx = (*source).x;
        let mut projy = (*source).y;
        let mut projz =
            (*source).z + (*attack).height * (*source).height / (*(*source).info).height;

        let mut angle = (*source).angle;

        projx += (*attack).xoffset * M_Cos(angle.wrapping_add(ANG90));
        projy += (*attack).xoffset * M_Sin(angle.wrapping_add(ANG90));

        let yoffset = if (*attack).yoffset != 0.0 {
            (*attack).yoffset
        } else {
            (*source).radius - 0.5
        };

        projx += yoffset * M_Cos(angle) * M_Cos((*source).vertangle);
        projy += yoffset * M_Sin(angle) * M_Cos((*source).vertangle);
        projz += yoffset * M_Sin((*source).vertangle);

        let projectile = P_MobjCreateObject(projx, projy, projz, r#type);

        // currentattack is held so that when a collision takes place
        // with another object, we know whether or not the object hit
        // can shake off the attack or is damaged by it.
        //
        (*projectile).currentattack = attack;
        mobj_t::SetRealSource(projectile, source);

        // check for blocking lines between source and projectile
        if P_MapCheckBlockingLine(source, projectile) {
            P_MobjExplodeMissile(projectile);
            return ptr::null_mut();
        }

        // launch sound
        let info = (*projectile).info;
        if !info.is_null() && !(*info).seesound.is_null() {
            let category = AttackSfxCat(source);
            let flags = SfxFlags(info);

            let sfx_source = if category == SNCAT_Player || category == SNCAT_Weapon {
                source
            } else {
                projectile
            };

            S_StartFX((*info).seesound, category, sfx_source.cast(), flags);
        }

        angle = R_PointToAngle(projx, projy, tx, ty);

        // Now add the fact that the target may be difficult to spot and
        // make the projectile's target the same as the sources. Only
        // do these if the object is not a dummy object, otherwise just
        // flag the missile not to trace: you cannot track a target that
        // does not exist...

        mobj_t::SetTarget(projectile, target);

        if target.is_null() {
            tz += (*attack).height;
        } else {
            (*projectile).extendedflags |= EF_FIRSTCHECK;

            if (*attack).flags & AF_Player == 0 {
                if (*target).flags & MF_FUZZY != 0 {
                    angle = angle.wrapping_add((P_RandomNegPos() << (ANGLEBITS - 12)) as angle_t);
                }

                if (*target).visibility < VISIBLE {
                    let turn = (P_RandomNegPos() * 64) as f32 * (VISIBLE - (*target).visibility);
                    angle = angle.wrapping_add(turn as i64 as angle_t);
                }
            }
        }

        // Calculate slope
        let mut slope = P_ApproxSlope(tx - projx, ty - projy, tz - projz);

        // -AJA- 1999/09/11: add in attack's angle & slope offsets.
        angle = angle.wrapping_sub((*attack).angle_offset);
        slope += (*attack).slope_offset;

        (angle, slope) = add_inaccuracy(source, attack, angle, slope);

        P_SetMobjDirAndSpeed(projectile, angle, slope, (*projectile).speed);
        CheckMissileSpawn(projectile);

        projectile
    }
}

/// See [`DoLaunchProjectile`].
unsafe fn LaunchProjectile(
    source: *mut mobj_t,
    mut target: *mut mobj_t,
    r#type: *const mobjtype_c,
) -> *mut mobj_t {
    // SAFETY: see above
    unsafe {
        let (mut tx, mut ty, mut tz) = (0.0, 0.0, 0.0);

        if !(*source).currentattack.is_null() && (*(*source).currentattack).flags & AF_NoTarget != 0
        {
            target = ptr::null_mut();
        }

        P_TargetTheory(source, target, &mut tx, &mut ty, &mut tz);

        DoLaunchProjectile(source, tx, ty, tz, target, r#type)
    }
}

/// This procedure has the same effect as
/// LaunchProjectile, but it calculates a point where the target
/// and missile will intersect.  This comes from the fact that to shoot
/// something, you have to aim slightly ahead of it.  It will also put
/// an end to circle-strafing.  :-)
///
/// -KM- 1998/10/29
/// -KM- 1998/12/16 Fixed it up.  Works quite well :-)
unsafe fn LaunchSmartProjectile(
    source: *mut mobj_t,
    target: *mut mobj_t,
    r#type: *const mobjtype_c,
) {
    // SAFETY: see above
    unsafe {
        let mut t: f32 = -1.0;
        let (mut mx, mut my) = (0.0, 0.0);

        if !target.is_null() {
            mx = (*target).mom.x;
            my = (*target).mom.y;

            let dx = (*source).x - (*target).x;
            let dy = (*source).y - (*target).y;

            let mut s = (*r#type).speed;
            if level_flags.fastparm {
                s *= (*r#type).fast;
            }

            let a = mx * mx + my * my - s * s;
            let b = 2.0 * (dx * mx + dy * my);
            let c = dx * dx + dy * dy;

            let (mut t1, mut t2): (f32, f32) = (-1.0, -1.0);

            // find solution to the quadratic equation
            if a != 0.0 && b * b - 4.0 * a * c >= 0.0 {
                t1 = -b + (b * b - 4.0 * a * c).sqrt();
                t1 /= 2.0 * a;

                t2 = -b - (b * b - 4.0 * a * c).sqrt();
                t2 /= 2.0 * a;
            }

            t = if t1 < 0.0 {
                t2
            } else if t2 < 0.0 || t1 < t2 {
                t1
            } else {
                t2
            };
        }

        if t <= 0.0 {
            // -AJA- when no target, fall back to "dumb mode"
            LaunchProjectile(source, target, r#type);
        } else {
            // -AJA- 2005/02/07: assumes target doesn't move up or down

            let tx = (*target).x + mx * t;
            let ty = (*target).y + my * t;
            let tz = MO_MIDZ(target);

            DoLaunchProjectile(source, tx, ty, tz, target, r#type);

            // -AJA- this doesn't seem correct / consistent
            // (turned off in C++: the source got the angle of the projectile)
        }
    }
}

unsafe fn Weakness_CheckHit(
    target: *const mobj_t,
    attack: *const atkdef_c,
    x: f32,
    y: f32,
    z: f32,
) -> bool {
    // SAFETY: see above
    unsafe {
        let weak = (*(*target).info).weak;

        if weak.classes == BITSET_EMPTY {
            return false;
        }

        debug!(
            "Weakness_CheckHit: target=[{}] classes=0x{:08x}",
            type_name((*target).info),
            weak.classes
        );

        if BITSET_EMPTY != (*attack).attack_class & !weak.classes {
            return false;
        }

        if (*target).height < 1.0 {
            return false;
        }

        // compute vertical position.  Clamping it means that a missile
        // which hits the target on the head (coming sharply down) will
        // still register as a head-shot.
        let z = ((z - (*target).z) / (*target).height).clamp(0.01, 0.99);

        debug!(
            "HEIGHT CHECK: {:.2} < {z:.2} < {:.2}",
            weak.height[0], weak.height[1]
        );

        if z < weak.height[0] || z > weak.height[1] {
            return false;
        }

        let ang = R_PointToAngle((*target).x, (*target).y, x, y).wrapping_sub((*target).angle);

        debug!(
            "ANGLE CHECK: {:.2} < {:.2} < {:.2}",
            ANG_2_FLOAT(weak.angle[0]),
            ANG_2_FLOAT(ang),
            ANG_2_FLOAT(weak.angle[1])
        );

        if weak.angle[0] <= weak.angle[1] {
            ang >= weak.angle[0] && ang <= weak.angle[1]
        } else {
            ang >= weak.angle[0] || ang <= weak.angle[1]
        }
    }
}

/// Called by PIT_CheckRelThing when a missile comes into
/// contact with another object. Placed here with
/// the other missile code for cleaner code.
///
/// Returns: -1 if missile should pass through.
///           0 if hit but no damage was done.
///          +1 if hit and damage was done.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_MissileContact(object: *mut mobj_t, target: *mut mobj_t) -> c_int {
    // SAFETY: see above
    unsafe {
        let source = (*object).source;
        let attack = (*object).currentattack;
        let info = (*target).info;

        if !source.is_null() {
            // check for ghosts (attack passes through)
            if !attack.is_null() && BITSET_EMPTY == (*attack).attack_class & !(*info).ghost {
                return -1;
            }

            if (*target).side & (*source).side != 0 {
                if (*target).hyperflags & HF_SIDEGHOST != 0 {
                    return -1;
                }

                if (*target).hyperflags & HF_SIDEIMMUNE != 0 {
                    return 0;
                }
            }

            if (*source).info == info && (*target).extendedflags & EF_DISLOYALTYPE == 0 {
                return 0;
            }

            if !attack.is_null()
                && (*target).extendedflags & EF_OWNATTACKHURTS == 0
                && (attack == (*info).rangeattack || attack == (*info).closecombat)
            {
                return 0;
            }
        }

        // transitional hack
        let damtype = if attack.is_null() {
            &raw const (*(*object).info).explode_damage
        } else {
            &raw const (*attack).damage
        };

        let mut damage = DAMAGE_COMPUTE(damtype);

        let mut weak_spot = false;

        // check for Weakness against the attack
        if Weakness_CheckHit(target, attack, (*object).x, (*object).y, MO_MIDZ(object)) {
            damage *= (*info).weak.multiply;
            weak_spot = true;
        }

        // check for immunity against the attack
        // As in C++, this looks at the missile instead of the target, see bug 49.
        if (*object).hyperflags & HF_INVULNERABLE != 0 {
            return 0;
        }

        if !weak_spot
            && !attack.is_null()
            && BITSET_EMPTY == (*attack).attack_class & !(*info).immunity
        {
            return 0;
        }

        // support for "tunnelling" missiles, which should only do damage at
        // the first impact.
        if (*object).extendedflags & EF_TUNNEL != 0 {
            // this hash is very basic, but should work OK
            let hash = target.addr() as u32;

            if (*object).tunnel_hash[0] == hash || (*object).tunnel_hash[1] == hash {
                return -1;
            }

            (*object).tunnel_hash[0] = (*object).tunnel_hash[1];
            (*object).tunnel_hash[1] = hash;
        }

        // Berserk handling
        if !(*object).player.is_null()
            && !attack.is_null()
            && (*(*object).player).powers[PW_Berserk as usize] != 0.0
        {
            damage *= (*attack).berserk_mul;
        }

        if damage == 0.0 {
            return 0;
        }

        P_DamageMobj(target, object, (*object).source, damage, damtype, weak_spot);
        1
    }
}

/// Called by PTR_ShootTraverse when a bullet comes into contact with
/// another object.  Needed so that the "DISLOYAL" special will behave
/// in the same manner for bullets as for missiles.
///
/// Note: also used for Close-Combat attacks.
///
/// Returns: -1 if bullet should pass through.
///           0 if hit but no damage was done.
///          +1 if hit and damage was done.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_BulletContact(
    source: *mut mobj_t,
    target: *mut mobj_t,
    mut damage: f32,
    damtype: *const damage_c,
    x: f32,
    y: f32,
    z: f32,
) -> c_int {
    // SAFETY: see above
    unsafe {
        let attack = (*source).currentattack;
        let info = (*target).info;

        // check for ghosts (attack passes through)
        if !attack.is_null() && BITSET_EMPTY == (*attack).attack_class & !(*info).ghost {
            return -1;
        }

        if (*target).side & (*source).side != 0 {
            if (*target).hyperflags & HF_SIDEGHOST != 0 {
                return -1;
            }

            if (*target).hyperflags & HF_SIDEIMMUNE != 0 {
                return 0;
            }
        }

        if (*source).info == info && (*target).extendedflags & EF_DISLOYALTYPE == 0 {
            return 0;
        }

        if !attack.is_null()
            && (*target).extendedflags & EF_OWNATTACKHURTS == 0
            && (attack == (*info).rangeattack || attack == (*info).closecombat)
        {
            return 0;
        }

        // ignore damage in GOD mode, or with INVUL powerup
        let player = (*target).player;
        if !player.is_null()
            && ((*player).cheats & CF_GODMODE != 0
                || (*player).powers[PW_Invulnerable as usize] > 0.0)
        {
            // emulate the thrust that P_DamageMobj() would have done
            if damage > 0.0 && (*target).flags & MF_NOCLIP == 0 {
                P_ThrustMobj(target, source, damage);
            }

            return 0;
        }

        let mut weak_spot = false;

        // check for Weakness against the attack
        if Weakness_CheckHit(target, attack, x, y, z) {
            damage *= (*info).weak.multiply;
            weak_spot = true;
        }

        // check for immunity against the attack
        if (*target).hyperflags & HF_INVULNERABLE != 0 {
            return 0;
        }

        if !weak_spot
            && !attack.is_null()
            && BITSET_EMPTY == (*attack).attack_class & !(*info).immunity
        {
            return 0;
        }

        if damage == 0.0 {
            return 0;
        }

        P_DamageMobj(target, source, source, damage, damtype, weak_spot);
        1
    }
}

/// Just spawns smoke behind an mobj: the smoke is
/// risen by giving it z momentum, in order to
/// prevent the smoke appearing uniform (which obviously
/// does not happen), the number of tics that the smoke
/// mobj has is "randomly" reduced, although the number
/// of tics never gets to zero or below.
///
/// -ACB- 1998/08/10 Written
/// -ACB- 1999/10/01 Check thing's current attack has a smoke projectile
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActCreateSmokeTrail(projectile: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*projectile).currentattack;

        if attack.is_null() {
            return;
        }

        if (*attack).puff.is_null() {
            M_WarnError(
                c"P_ActCreateSmokeTrail: attack %s has no PUFF object\n".as_ptr(),
                (*attack).name.data,
            );
            return;
        }

        // spawn a puff of smoke behind the rocket
        let smoke = P_MobjCreateObject(
            (*projectile).x - (*projectile).mom.x / 2.0,
            (*projectile).y - (*projectile).mom.y / 2.0,
            (*projectile).z,
            (*attack).puff,
        );

        (*smoke).mom.z = (*(*smoke).info).float_speed;
        (*smoke).tics -= M_Random() & 3;

        if (*smoke).tics < 1 {
            (*smoke).tics = 1;
        }
    }
}

/// Sets the horizontal speed of a projectile to its angle.
unsafe fn set_horizontal_speed(projectile: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*projectile).mom.x = (*projectile).speed * M_Cos((*projectile).angle);
        (*projectile).mom.y = (*projectile).speed * M_Sin((*projectile).angle);
    }
}

/// This projectile will alter its course to intercept its
/// target, if is possible for this procedure to be called
/// and nothing results because of a chance that the
/// projectile will not chase its target.
///
/// As this code is based on the revenant tracer, it did use
/// a bit check on the current gametic - which was why every so
/// often a revenant fires a missile straight and not one that
/// homes in on its target: If the gametic has bits 1+2 on
/// (which boils down to 1 in every 4 tics), the trick in this
/// is that - in conjuntion with the tic count for the
/// tracing object's states - the tracing will always fail or
/// pass the check: if it passes first time, it will always
/// pass and vice versa. The problem with this was two fold:
/// demos will go out of sync if the starting gametic if different
/// from when the demo was recorded (which admittly is easily
/// fixable), the second is that for someone designing a new
/// tracing projectile it would be more than a bit confusing to
/// joe "dooming" public.
///
/// The new system that affects the original gameplay slightly is
/// to get a random chance of the projectile not homing in on its
/// target and working this out first time round, the test result
/// is recorded (by clearing the 'target' field).
///
/// -ACB- 1998/08/10
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActHomingProjectile(projectile: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*projectile).currentattack;

        if attack.is_null() {
            return;
        }

        if (*attack).flags & AF_TraceSmoke != 0 {
            P_ActCreateSmokeTrail(projectile);
        }

        if (*projectile).extendedflags & EF_FIRSTCHECK != 0 {
            (*projectile).extendedflags &= !EF_FIRSTCHECK;

            if P_RandomTest((*attack).notracechance) {
                mobj_t::SetTarget(projectile, ptr::null_mut());
                return;
            }
        }

        let destination = (*projectile).target;

        if destination.is_null() || (*destination).health <= 0.0 {
            return;
        }

        // change angle
        let exact = R_PointToAngle(
            (*projectile).x,
            (*projectile).y,
            (*destination).x,
            (*destination).y,
        );
        let mut angle = (*projectile).angle;

        if exact != angle {
            if exact.wrapping_sub(angle) > ANG180 {
                angle = angle.wrapping_sub((*attack).trace_angle);

                if exact.wrapping_sub(angle) < ANG180 {
                    angle = exact;
                }
            } else {
                angle = angle.wrapping_add((*attack).trace_angle);

                if exact.wrapping_sub(angle) > ANG180 {
                    angle = exact;
                }
            }
        }

        (*projectile).angle = angle;
        set_horizontal_speed(projectile);

        // change slope
        let mut slope = P_ApproxSlope(
            (*destination).x - (*projectile).x,
            (*destination).y - (*projectile).y,
            MO_MIDZ(destination) - (*projectile).z,
        );

        slope *= (*projectile).speed;

        if slope < (*projectile).mom.z {
            (*projectile).mom.z -= 0.125;
        } else {
            (*projectile).mom.z += 0.125;
        }
    }
}

/// This projectile will alter its course to intercept its target,
/// or explode if it has reached it.  Used by the bossbrain cube.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActHomeToSpot(projectile: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let target = (*projectile).target;

        if target.is_null() {
            P_MobjExplodeMissile(projectile);
            return;
        }

        let dx = (*target).x - (*projectile).x;
        let dy = (*target).y - (*projectile).y;
        let dz = (*target).z - (*projectile).z;

        let ck_radius = (*target).radius + (*projectile).radius + 2.0;
        let ck_height = (*target).height + (*projectile).height + 2.0;

        // reached target ?
        if dx.abs() <= ck_radius && dy.abs() <= ck_radius && dz.abs() <= ck_height {
            P_MobjExplodeMissile(projectile);
            return;
        }

        // calculate new angles
        let angle = R_PointToAngle(0.0, 0.0, dx, dy);
        let slope = P_ApproxSlope(dx, dy, dz);

        P_SetMobjDirAndSpeed(projectile, angle, slope, (*projectile).speed);
    }
}

// left side = angle modifier
// right side = object or projectile (true for object).
const spreadorder: [(angle_t, bool); 7] = [
    (ANG90 / 8, true),
    (ANG90 / 8, false),
    ((ANG90 / 8).wrapping_neg(), true),
    ((ANG90 / 4).wrapping_neg(), false),
    ((ANG90 / 16).wrapping_neg(), false),
    (ANG90 / 16, false),
    // C++ has no such entry and reads behind the table, see bug 46.  These are the values
    // in its release build, about -0.1 degrees.
    ((1358601 as angle_t).wrapping_neg(), true),
];

/// Due to the unique way of handling that the mancubus fires, it is necessary
/// to write a single procedure to handle the firing. In real terms it amounts
/// to a glorified hack; The table holds the angle modifier and the choice of
/// whether the firing object or the projectile is affected. This procedure
/// should NOT be used for players as it will alter the player's mobj, bypassing
/// the normal player controls; The only reason for its existance is to maintain
/// the original mancubus behaviour. Although it is possible to make this generic,
/// the benefits of doing so are minimal. Purist function....
///
/// -ACB- 1998/08/15
unsafe fn LaunchOrderedSpread(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*mo).currentattack;

        if attack.is_null() {
            return;
        }

        // it counts in steps of 2, because each entry was two numbers in C++
        let mut count = (*mo).spreadcount;

        if !(0..=12).contains(&count) {
            count = 0;
            (*mo).spreadcount = 0;
        }

        let (modifier, is_object) = spreadorder[count as usize / 2];

        // object or projectile?
        // true --> the object, false --> the projectile.
        if is_object {
            (*mo).angle = (*mo).angle.wrapping_add(modifier);

            LaunchProjectile(mo, (*mo).target, (*attack).atk_mobj);
        } else {
            let projectile = LaunchProjectile(mo, (*mo).target, (*attack).atk_mobj);
            if projectile.is_null() {
                return;
            }

            (*projectile).angle = (*projectile).angle.wrapping_add(modifier);
            set_horizontal_speed(projectile);
        }

        (*mo).spreadcount += 2;
    }
}

/// This is a the generic function that should be used for a spreader like
/// mancubus, although its random nature would certainly be a change to the
/// ordered method used now. The random number is bit shifted to the right
/// and then the ANG90 is divided by it, the first bit of the RN is checked
/// to detemine if the angle is change is negative or not (approx 50% chance).
/// The result is the modifier for the projectile's angle.
///
/// -ACB- 1998/08/15
unsafe fn LaunchRandomSpread(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*mo).currentattack;

        if attack.is_null() {
            return;
        }

        let projectile = LaunchProjectile(mo, (*mo).target, (*attack).atk_mobj);
        if projectile.is_null() {
            return;
        }

        let i = (P_Random() & 127) as angle_t;

        if i >> 1 != 0 {
            let mut spreadangle = ANG90 / (i >> 1);

            if i & 1 != 0 {
                spreadangle = spreadangle.wrapping_neg();
            }

            (*projectile).angle = (*projectile).angle.wrapping_add(spreadangle);
        }

        set_horizontal_speed(projectile);
    }
}

//-------------------------------------------------------------------
//-------------------LINEATTACK ATTACK ROUTINES-----------------------
//-------------------------------------------------------------------

unsafe fn attack_range(attack: *const atkdef_c) -> f32 {
    // SAFETY: see above
    unsafe {
        if (*attack).range > 0.0 {
            (*attack).range
        } else {
            MISSILERANGE
        }
    }
}

/// The damage of an attack, which is higher for a player with Berserk.
unsafe fn attack_damage(mo: *const mobj_t, attack: *const atkdef_c) -> f32 {
    // SAFETY: see above
    unsafe {
        let damage = DAMAGE_COMPUTE(&raw const (*attack).damage);

        // -KM- 1998/11/25 Berserk ability
        // -ACB- 2004/02/04 Only zero is off
        if !(*mo).player.is_null() && (*(*mo).player).powers[PW_Berserk as usize] != 0.0 {
            damage * (*attack).berserk_mul
        } else {
            damage
        }
    }
}

// -KM- 1998/11/25 Added uncertainty to the z component of the line.
unsafe fn ShotAttack(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*mo).currentattack;

        if attack.is_null() {
            return;
        }

        let range = attack_range(attack);

        // -ACB- 1998/09/05 Remember to use the object angle, fool!
        let mut objangle = (*mo).angle;
        let mut objslope = 0.0;

        if (!(*mo).player.is_null() && (*mo).target.is_null()) || (*attack).flags & AF_NoTarget != 0
        {
            objslope = M_Tan((*mo).vertangle);
        } else {
            P_AimLineAttack(mo, objangle, range, &mut objslope);
        }

        if !(*attack).sound.is_null() {
            S_StartFX((*attack).sound, AttackSfxCat(mo), mo.cast(), 0);
        }

        // -AJA- 1999/09/10: apply the attack's angle offsets.
        objangle = objangle.wrapping_sub((*attack).angle_offset);
        objslope += (*attack).slope_offset;

        for _ in 0..(*attack).count {
            let (angle, slope) = add_inaccuracy(mo, attack, objangle, objslope);
            let damage = attack_damage(mo, attack);

            P_LineAttack(
                mo,
                angle,
                range,
                slope,
                damage,
                &raw const (*attack).damage,
                (*attack).puff,
            );
        }
    }
}

// -KM- 1998/11/25 BFG Spray attack.  Must be used from missiles.
//   Will do a BFG spray on every monster in sight.
unsafe fn SprayAttack(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*mo).currentattack;

        if attack.is_null() {
            return;
        }

        let range = attack_range(attack);

        // offset angles from its attack angle
        for i in 0..40 {
            let an = (*mo)
                .angle
                .wrapping_sub(ANG90 / 2)
                .wrapping_add(ANG90 / 40 * i);

            // mo->source is the originator (player) of the missile
            let source = if (*mo).source.is_null() {
                mo
            } else {
                (*mo).source
            };
            let target = P_AimLineAttack(source, an, range, ptr::null_mut());

            if target.is_null() {
                continue;
            }

            let ball = P_MobjCreateObject(
                (*target).x,
                (*target).y,
                (*target).z + (*target).height / 4.0,
                (*attack).atk_mobj,
            );

            mobj_t::SetTarget(ball, (*mo).target);

            // check for immunity against the attack
            if (*target).hyperflags & HF_INVULNERABLE != 0 {
                continue;
            }

            if BITSET_EMPTY == (*attack).attack_class & !(*(*target).info).immunity {
                continue;
            }

            let damage = attack_damage(mo, attack);

            if damage != 0.0 {
                P_DamageMobj(
                    target,
                    ptr::null_mut(),
                    (*mo).source,
                    damage,
                    &raw const (*attack).damage,
                    false,
                );
            }
        }
    }
}

unsafe fn DoMeleeAttack(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*mo).currentattack;
        let damtype = &raw const (*attack).damage;

        let range = attack_range(attack);
        let damage = attack_damage(mo, attack);

        // -KM- 1998/12/21 Use Line attack so bullet puffs are spawned.

        if !DecideMeleeAttack(mo, attack) {
            let slope = M_Tan((*mo).vertangle);
            P_LineAttack(
                mo,
                (*mo).angle,
                range,
                slope,
                damage,
                damtype,
                (*attack).puff,
            );
            return;
        }

        if !(*attack).sound.is_null() {
            S_StartFX((*attack).sound, AttackSfxCat(mo), mo.cast(), 0);
        }

        let mut slope = 0.0;

        P_AimLineAttack(mo, (*mo).angle, range, &mut slope);

        P_LineAttack(
            mo,
            (*mo).angle,
            range,
            slope,
            damage,
            damtype,
            (*attack).puff,
        );
    }
}

//-------------------------------------------------------------------
//--------------------TRACKER HANDLING ROUTINES----------------------
//-------------------------------------------------------------------

//
// A Tracker is an object that follows its target, by being on top of
// it. This is the attack style used by an Arch-Vile. The first routines
// handle the tracker itself, the last two are called by the source of
// the tracker.
//

/// Called by the tracker to follow its target.
///
/// -ACB- 1998/08/22
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTrackerFollow(tracker: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let destination = (*tracker).target;

        if destination.is_null() || (*tracker).source.is_null() {
            return;
        }

        // Can the parent of the tracker see the target?
        if !P_CheckSight((*tracker).source, destination) {
            return;
        }

        let angle = (*destination).angle;

        P_ChangeThingPosition(
            tracker,
            (*destination).x + 24.0 * M_Cos(angle),
            (*destination).y + 24.0 * M_Sin(angle),
            (*destination).z,
        );
    }
}

/// Called by the tracker to make its active sound: also tracks
///
/// -ACB- 1998/08/22
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTrackerActive(tracker: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        if !(*(*tracker).info).activesound.is_null() {
            start_sound(tracker, (*(*tracker).info).activesound, 0);
        }

        P_ActTrackerFollow(tracker);
    }
}

/// Called by the tracker to make its launch (see) sound: also tracks
///
/// -ACB- 1998/08/22
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTrackerStart(tracker: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        if !(*(*tracker).info).seesound.is_null() {
            start_sound(tracker, (*(*tracker).info).seesound, 0);
        }

        P_ActTrackerFollow(tracker);
    }
}

/// This procedure starts a tracking object off and links
/// the tracker and the monster together.
///
/// -ACB- 1998/08/22
unsafe fn LaunchTracker(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*object).currentattack;
        let target = (*object).target;

        if attack.is_null() || target.is_null() {
            return;
        }

        let tracker = P_MobjCreateObject((*target).x, (*target).y, (*target).z, (*attack).atk_mobj);

        // link the tracker to the object
        mobj_t::SetTracer(object, tracker);

        // tracker source is the object
        mobj_t::SetRealSource(tracker, object);

        // tracker's target is the object's target
        mobj_t::SetTarget(tracker, target);

        P_ActTrackerFollow(tracker);
    }
}

/// Called by the object that launched the tracker to
/// cause damage to its target and a radius attack
/// (explosion) at the location of the tracker.
///
/// -ACB- 1998/08/22
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActEffectTracker(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*object).currentattack;
        let target = (*object).target;

        if target.is_null() || attack.is_null() {
            return;
        }

        if (*attack).flags & AF_FaceTarget != 0 {
            P_ActFaceTarget(object);
        }

        if (*attack).flags & AF_NeedSight != 0 && !P_CheckSight(object, target) {
            return;
        }

        if !(*attack).sound.is_null() {
            start_sound(object, (*attack).sound, 0);
        }

        let angle = (*object).angle;
        let tracker = (*object).tracer;

        let damtype = &raw const (*attack).damage;
        let damage = DAMAGE_COMPUTE(damtype);

        if damage != 0.0 {
            P_DamageMobj(target, object, object, damage, damtype, false);
        }

        // -ACB- 2000/03/11 Check for zero mass
        let mass = (*(*target).info).mass;
        (*target).mom.z = if mass != 0.0 { 1000.0 / mass } else { 2000.0 };

        if tracker.is_null() {
            return;
        }

        // move the tracker between the object and the object's target

        P_ChangeThingPosition(
            tracker,
            (*target).x - 24.0 * M_Cos(angle),
            (*target).y - 24.0 * M_Sin(angle),
            (*target).z,
        );

        explode(tracker, object, object, false);
    }
}

//-----------------------------------------------------------------
//--------------------BOSS HANDLING PROCEDURES---------------------
//-----------------------------------------------------------------

unsafe fn ShootToSpot(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Note: using a static int here for better randomness.
        // -AJA- FIXME: should be global to allow synchronisation in Netgames
        static current_spot: AtomicI32 = AtomicI32::new(0);

        let attack = (*object).currentattack;

        if attack.is_null() {
            return;
        }

        if brain_spots.number < 0 {
            let spitspot = (*(*object).info).spitspot;

            if spitspot.is_null() {
                M_WarnError(
                    c"Thing [%s] used SHOOT_TO_SPOT attack, but has no SPIT_SPOT\n".as_ptr(),
                    (*(*object).info).name.data,
                );
                return;
            }

            P_LookForShootSpots(spitspot);
        }

        if brain_spots.number == 0 {
            return;
        }

        SYS_ASSERT!(!brain_spots.targets.is_null());
        SYS_ASSERT!(brain_spots.number > 0);

        let spot = (current_spot.load(Ordering::Relaxed) + P_Random()) % brain_spots.number;
        current_spot.store(spot, Ordering::Relaxed);

        LaunchProjectile(
            object,
            *brain_spots.targets.add(spot as usize),
            (*attack).atk_mobj,
        );
    }
}

//-------------------------------------------------------------------
//-------------------OBJECT-SPAWN-OBJECT HANDLING--------------------
//-------------------------------------------------------------------

/// An Object spawns another object and is spawned in the state specificed
/// by attack->objinitstate. The procedure is based on the A_PainShootSkull
/// which is the routine for shooting skulls from a pain elemental. In
/// this the object being created is decided in the attack. This
/// procedure also used the new blocking line check to see if
/// the object is spawned across a blocking line, if so the procedure
/// terminates.
///
/// -ACB- 1998/08/23
unsafe fn ObjectSpawning(parent: *mut mobj_t, mut angle: angle_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*parent).currentattack;

        if attack.is_null() {
            return;
        }

        let shoottype = (*attack).spawnedobj;

        if shoottype.is_null() {
            I_Error(&format!(
                "Object [{}] uses spawning attack [{}], but no object specified.\n",
                type_name((*parent).info),
                text((*attack).name.data)
            ));
        }

        if (*attack).spawn_limit > 0 {
            let mut count = 0;
            let mut mo = mobjlisthead;

            while !mo.is_null() {
                if (*mo).info == shoottype {
                    count += 1;
                    if count >= (*attack).spawn_limit {
                        return;
                    }
                }
                mo = (*mo).next;
            }
        }

        // -AJA- 1999/09/10: apply the angle offset of the attack.
        angle = angle.wrapping_sub((*attack).angle_offset);
        let slope = M_Tan((*parent).vertangle) + (*attack).slope_offset;

        let mut spawnx = (*parent).x;
        let mut spawny = (*parent).y;
        let spawnz = (*parent).z + (*attack).height;

        if (*attack).flags & AF_PrestepSpawn != 0 {
            let prestep = 4.0 + 1.5 * (*parent).radius + (*shoottype).radius;

            spawnx += prestep * M_Cos(angle);
            spawny += prestep * M_Sin(angle);
        }

        let child = P_MobjCreateObject(spawnx, spawny, spawnz, shoottype);

        // -KM- 1999/01/31 Explode objects over remove them.
        // -AJA- 2000/02/01: Remove now the default.
        let remove = || {
            if (*attack).flags & AF_KillFailedSpawn != 0 {
                P_KillMobj(parent, child, ptr::null(), false);
            } else {
                P_RemoveMobj(child);
            }
        };

        // Blocking line detected between object and spawnpoint?
        if P_MapCheckBlockingLine(parent, child) {
            remove();
            return;
        }

        if !(*attack).sound.is_null() {
            S_StartFX((*attack).sound, AttackSfxCat(parent), parent.cast(), 0);
        }

        // If the object cannot move from its position, remove it or kill it.
        if !P_TryMove(child, (*child).x, (*child).y) {
            remove();
            return;
        }

        if (*attack).flags & AF_NoTarget == 0 {
            mobj_t::SetTarget(child, (*parent).target);
        }

        mobj_t::SetSupportObj(child, parent);

        (*child).side = (*parent).side;

        // -AJA- 2004/09/27: keep ambush status of parent
        (*child).flags |= (*parent).flags & MF_AMBUSH;

        // -AJA- 1999/09/25: Set the initial direction & momentum when
        //       the ANGLED_SPAWN attack special is used.
        if (*attack).flags & AF_AngledSpawn != 0 {
            P_SetMobjDirAndSpeed(child, angle, slope, (*attack).assault_speed);
        }

        P_SetMobjStateDeferred(child, (*attack).objinitstate, 0);
    }
}

/// Spawns three objects at 90, 180 and 270 degrees. This is essentially
/// another purist function to support the death sequence of the Pain
/// elemental. However it could be used as in conjunction with radius
/// triggers to generate a nice teleport spawn invasion.
///
/// -ACB- 1998/08/23 (I think....)
unsafe fn ObjectTripleSpawn(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        for turn in [ANG90, ANG180, ANG270] {
            ObjectSpawning(object, (*object).angle.wrapping_add(turn));
        }
    }
}

//-------------------------------------------------------------------
//-------------------SKULLFLY HANDLING ROUTINES----------------------
//-------------------------------------------------------------------

/// This is the attack procedure for objects that launch themselves
/// at their target like a missile.
///
/// -ACB- 1998/08/16
unsafe fn SkullFlyAssault(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*object).currentattack;

        if attack.is_null() {
            return;
        }

        if (*object).target.is_null() && (*object).player.is_null() {
            // -AJA- 2000/09/29: fix for the zombie lost soul bug
            // -AJA- 2000/10/22: monsters only !  Don't stuff up gibs/missiles.
            if (*object).extendedflags & EF_MONSTER != 0 {
                (*object).flags |= MF_SKULLFLY;
            }
            return;
        }

        let mut speed = (*attack).assault_speed;

        // -KM- 1999/01/31 Fix skulls in nightmare mode
        if level_flags.fastparm {
            speed *= (*(*object).info).fast;
        }

        if !(*attack).initsound.is_null() {
            start_sound(object, (*attack).initsound, 0);
        }

        (*object).flags |= MF_SKULLFLY;

        // determine destination
        let (mut tx, mut ty, mut tz) = (0.0, 0.0, 0.0);

        P_TargetTheory(object, (*object).target, &mut tx, &mut ty, &mut tz);

        let slope = P_ApproxSlope(tx - (*object).x, ty - (*object).y, tz - (*object).z);

        P_SetMobjDirAndSpeed(object, (*object).angle, slope, speed);
    }
}

/// Used when a flying object hammers into another object when on the
/// attack. Replaces the code in PIT_Checkthing.
///
/// -ACB- 1998/07/29: Written
///
/// -AJA- 1999/09/12: Now uses P_SetMobjStateDeferred, since this
///                   routine can be called by TryMove/PIT_CheckRelThing.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SlammedIntoObject(object: *mut mobj_t, target: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*object).currentattack;

        if !attack.is_null() {
            // -KM- 1999/01/31 Only hurt shootable objects...
            if !target.is_null() && (*target).flags & MF_SHOOTABLE != 0 {
                let damtype = &raw const (*attack).damage;
                let damage = DAMAGE_COMPUTE(damtype);

                P_DamageMobj(target, object, object, damage, damtype, false);
            }

            // the damage can change the attack of the object
            let sound = (*(*object).currentattack).sound;
            if !sound.is_null() {
                start_sound(object, sound, 0);
            }
        }

        (*object).flags &= !MF_SKULLFLY;
        (*object).mom = vec3_t {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };

        P_SetMobjStateDeferred(object, (*(*object).info).idle_state, 0);
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_UseThing(
    user: *mut mobj_t,
    thing: *mut mobj_t,
    open_bottom: f32,
    open_top: f32,
) -> bool {
    // SAFETY: see above
    unsafe {
        // Called when this thing is attempted to be used (i.e. by pressing
        // the spacebar near it) by the player.  Returns true if successfully
        // used, or false if other things should be checked.

        // item is disarmed ?
        if (*thing).flags & MF_TOUCHY == 0 {
            return false;
        }

        // can be reached ?
        let open_top = open_top.min((*thing).z + (*thing).height);
        let open_bottom = open_bottom.max((*thing).z);

        if (*user).z >= open_top || (*user).z + (*user).height + USE_Z_RANGE < open_bottom {
            return false;
        }

        // OK, disarm and put into touch states
        SYS_ASSERT!((*(*thing).info).touch_state > 0);

        (*thing).flags &= !MF_TOUCHY;
        P_SetMobjStateDeferred(thing, (*(*thing).info).touch_state, 0);

        true
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_TouchyContact(touchy: *mut mobj_t, victim: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Used whenever a thing comes into contact with a TOUCHY object.
        //
        // -AJA- 1999/09/12: Now uses P_SetMobjStateDeferred, since this
        //       routine can be called by TryMove/PIT_CheckRelThing.

        // dead thing touching. Can happen with a sliding player corpse.
        if (*victim).health <= 0.0 {
            return;
        }

        // don't harm the grenadier...
        if (*touchy).source == victim {
            return;
        }

        mobj_t::SetTarget(touchy, victim);
        (*touchy).flags &= !MF_TOUCHY; // disarm

        if (*(*touchy).info).touch_state != S_NULL {
            P_SetMobjStateDeferred(touchy, (*(*touchy).info).touch_state, 0);
        } else {
            P_MobjExplodeMissile(touchy);
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTouchyRearm(touchy: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*touchy).flags |= MF_TOUCHY;
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActTouchyDisarm(touchy: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*touchy).flags &= !MF_TOUCHY;
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActBounceRearm(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*mo).extendedflags &= !EF_JUSTBOUNCED;
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActBounceDisarm(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*mo).extendedflags |= EF_JUSTBOUNCED;
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActDropItem(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let mut info = (*(*mo).info).dropitem;

        let par: *mut c_void = action_par(mo);
        if !par.is_null() {
            info = bridge_mobj_strref(par);
        }

        if info.is_null() {
            M_WarnError(
                c"P_ActDropItem: %s specifies no item to drop.\n".as_ptr(),
                (*(*mo).info).name.data,
            );
            return;
        }

        // unlike normal drops, these ones are displaced randomly

        let dx = P_RandomNegPos() as f32 * (*(*mo).info).radius / 255.0;
        let dy = P_RandomNegPos() as f32 * (*(*mo).info).radius / 255.0;

        let item = P_MobjCreateObject((*mo).x + dx, (*mo).y + dy, (*mo).floorz, info);
        SYS_ASSERT!(!item.is_null());

        (*item).flags |= MF_DROPPED;
        (*item).flags &= !MF_SOLID;

        (*item).angle = (*mo).angle;

        // allow respawning
        (*item).spawnpoint.x = (*item).x;
        (*item).spawnpoint.y = (*item).y;
        (*item).spawnpoint.z = (*item).z;
        (*item).spawnpoint.angle = (*item).angle;
        (*item).spawnpoint.vertangle = (*item).vertangle;
        (*item).spawnpoint.info = info;
        (*item).spawnpoint.flags = 0;
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActSpawn(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let par: *mut c_void = action_par(mo);

        if par.is_null() {
            I_Error("SPAWN() action used without a object name!\n");
        }

        let info = bridge_mobj_strref(par);
        SYS_ASSERT!(!info.is_null());

        let item = P_MobjCreateObject((*mo).x, (*mo).y, (*mo).z, info);
        SYS_ASSERT!(!item.is_null());

        (*item).angle = (*mo).angle;
        (*item).side = (*mo).side;

        mobj_t::SetSource(item, mo);
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActPathCheck(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Checks if the creature is a path follower, and if so enters the
        // meander states.

        if (*mo).path_trigger.is_null() || (*(*mo).info).meander_state == S_NULL {
            return;
        }

        P_SetMobjStateDeferred(mo, (*(*mo).info).meander_state, 0);

        (*mo).movedir = DI_SLOWTURN;
        (*mo).movecount = 0;
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActPathFollow(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // For path-following creatures (spawned via RTS), makes the creature
        // follow the path by trying to get to the next node.

        if (*mo).path_trigger.is_null() {
            return;
        }

        if RAD_CheckReachedTrigger(mo) {
            // reached the very last one ?
            if (*mo).path_trigger.is_null() {
                (*mo).movedir = DI_NODIR;
                return;
            }

            (*mo).movedir = DI_SLOWTURN;
            return;
        }

        let path = (*mo).path_trigger;

        let dx = (*path).x - (*mo).x;
        let dy = (*path).y - (*mo).y;

        let mut diff = R_PointToAngle(0.0, 0.0, dx, dy).wrapping_sub((*mo).angle);

        // movedir value:
        //   0 for slow turning.
        //   1 for fast turning.
        //   2 for walking.
        //   3 for evasive maneouvres.

        // if (mo->movedir < 2)

        if (*mo).movedir == DI_SLOWTURN || (*mo).movedir == DI_FASTTURN {
            if diff > ANG1 * 15 && diff < ANG_MAX - ANG1 * 15 {
                let step = ANG1 * 30;
                let turn = P_Random() as angle_t * (step >> 8);

                (*mo).angle = if diff < ANG180 {
                    (*mo).angle.wrapping_add(turn)
                } else {
                    (*mo).angle.wrapping_sub(turn)
                };

                return;
            }

            // we are now facing the next node
            (*mo).angle = (*mo).angle.wrapping_add(diff);
            (*mo).movedir = DI_WALKING;

            diff = 0;
        }

        if (*mo).movedir == DI_WALKING {
            if diff < ANG1 * 30 {
                (*mo).angle = (*mo).angle.wrapping_add(ANG1 * 2);
            } else if diff > ANG_MAX - ANG1 * 30 {
                (*mo).angle = (*mo).angle.wrapping_sub(ANG1 * 2);
            } else {
                (*mo).movedir = DI_SLOWTURN;
            }

            if !P_Move(mo, true) {
                (*mo).movedir = DI_EVASIVE;
                (*mo).angle = (P_Random() as angle_t) << (ANGLEBITS - 8);
                (*mo).movecount = 1 + (P_Random() & 7);
            }
            return;
        }

        // make evasive maneouvres
        (*mo).movecount -= 1;

        if (*mo).movecount <= 0 {
            (*mo).movedir = DI_FASTTURN;
            return;
        }

        P_Move(mo, true);
    }
}

//-------------------------------------------------------------------
//--------------------ATTACK HANDLING PROCEDURES---------------------
//-------------------------------------------------------------------

/// When an object goes on the attack, it current attack is handled here;
/// the attack type is discerned and the assault is launched.
///
/// -ACB- 1998/08/07
unsafe fn P_DoAttack(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*object).currentattack;

        SYS_ASSERT!(!attack.is_null());

        match (*attack).attackstyle {
            ATK_CLOSECOMBAT => DoMeleeAttack(object),

            ATK_PROJECTILE => {
                LaunchProjectile(object, (*object).target, (*attack).atk_mobj);
            }

            ATK_SMARTPROJECTILE => {
                LaunchSmartProjectile(object, (*object).target, (*attack).atk_mobj);
            }

            ATK_RANDOMSPREAD => LaunchRandomSpread(object),
            ATK_SHOOTTOSPOT => ShootToSpot(object),
            ATK_SHOT => ShotAttack(object),
            ATK_SKULLFLY => SkullFlyAssault(object),
            ATK_SPAWNER => ObjectSpawning(object, (*object).angle),
            ATK_SPREADER => LaunchOrderedSpread(object),
            ATK_TRACKER => LaunchTracker(object),
            ATK_TRIPLESPAWNER => ObjectTripleSpawn(object),

            // -KM- 1998/11/25 Added spray attack
            ATK_SPRAY => SprayAttack(object),

            // THIS SHOULD NOT HAPPEN
            _ => {
                if strict_errors {
                    I_Error(&format!(
                        "P_DoAttack: {} has an unknown attack type.\n",
                        type_name((*object).info)
                    ));
                }
            }
        }
    }
}

/// This is called at end of a set of states that can result in
/// either a closecombat or ranged attack. The procedure checks
/// to see if the target is within melee range and picks the
/// approiate attack.
///
/// -ACB- 1998/08/07
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActComboAttack(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        if (*object).target.is_null() {
            return;
        }

        let info = (*object).info;
        let attack = if DecideMeleeAttack(object, (*info).closecombat) {
            (*info).closecombat
        } else {
            (*info).rangeattack
        };

        if !attack.is_null() {
            do_attack_on_target(object, attack);
        }
    }
}

/// The common part of the attacks below.
unsafe fn do_attack_on_target(object: *mut mobj_t, attack: *const atkdef_c) {
    // SAFETY: see above
    unsafe {
        if (*attack).flags & AF_FaceTarget != 0 {
            P_ActFaceTarget(object);
        }

        if (*attack).flags & AF_NeedSight != 0
            && ((*object).target.is_null() || !P_CheckSight(object, (*object).target))
        {
            return;
        }

        (*object).currentattack = attack;
        P_DoAttack(object);
    }
}

/// The attack in the parameter of the action, or else `default`.
unsafe fn attack_of_action(object: *const mobj_t, default: *const atkdef_c) -> *const atkdef_c {
    // SAFETY: see above
    unsafe {
        // -AJA- 1999/08/10: Multiple attack support.
        let attack: *const atkdef_c = action_par(object);

        if attack.is_null() { default } else { attack }
    }
}

/// Setup a close combat assault
///
/// -ACB- 1998/08/07
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActMeleeAttack(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = attack_of_action(object, (*(*object).info).closecombat);

        if attack.is_null() {
            M_WarnError(
                c"P_ActMeleeAttack: %s has no close combat attack.\n".as_ptr(),
                (*(*object).info).name.data,
            );
            return;
        }

        do_attack_on_target(object, attack);
    }
}

/// Setup an attack at range
///
/// -ACB- 1998/08/07
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActRangeAttack(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = attack_of_action(object, (*(*object).info).rangeattack);

        if attack.is_null() {
            M_WarnError(
                c"P_ActRangeAttack: %s hasn't got a range attack.\n".as_ptr(),
                (*(*object).info).name.data,
            );
            return;
        }

        do_attack_on_target(object, attack);
    }
}

/// Setup an attack that is not defined as close or range. can be
/// used to act as a follow attack for close or range, if you want one to
/// add to the others.
///
/// -ACB- 1998/08/24
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActSpareAttack(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = attack_of_action(object, (*(*object).info).spareattack);

        if attack.is_null() {
            return;
        }

        // unlike the others, it also works without a target
        if !(*object).target.is_null() {
            do_attack_on_target(object, attack);
            return;
        }

        (*object).currentattack = attack;
        P_DoAttack(object);
    }
}

/// This procedure will be called inbetween firing on an object
/// that will fire repeatly (Chaingunner/Arachontron etc...), the
/// purpose of this is to see if the object should refire and
/// performs checks to that effect, first there is a check to see
/// if the object will keep firing regardless and the others
/// check if the the target exists, is alive and within view. The
/// only other code here is a stealth check: a object with stealth
/// capabilitys will lose the ability while firing.
///
/// -ACB- 1998/08/10
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActRefireCheck(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let attack = (*object).currentattack;

        if attack.is_null() {
            return;
        }

        if (*attack).flags & AF_FaceTarget != 0 {
            P_ActFaceTarget(object);
        }

        // Random chance that object will keep firing regardless
        if P_RandomTest((*attack).keepfirechance) {
            return;
        }

        let target = (*object).target;

        if target.is_null() || (*target).health <= 0.0 || !P_CheckSight(object, target) {
            if (*(*object).info).chase_state != S_NULL {
                P_SetMobjStateDeferred(object, (*(*object).info).chase_state, 0);
            }
        } else if (*object).flags & MF_STEALTH != 0 {
            (*object).vis_target = VISIBLE;
        }
    }
}

/// Enter reload states if the monster has shot a certain number of
/// shots (given by RELOAD_SHOTS command).
///
/// -AJA- 2004/11/15: added this.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActReloadCheck(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*object).shot_count += 1;

        if (*object).shot_count >= (*(*object).info).reload_shots {
            (*object).shot_count = 0;

            if (*(*object).info).reload_state != S_NULL {
                P_SetMobjStateDeferred(object, (*(*object).info).reload_state, 0);
            }
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActReloadReset(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*object).shot_count = 0;
    }
}

//---------------------------------------------
//-----------LOOKING AND CHASING---------------
//---------------------------------------------

/// Sets an object up to target a previously stored object.
///
/// -ACB- 2000/06/20 Re-written and Simplified
///
/// -AJA- 2009/07/05 Rewritten again, using the blockmap
unsafe fn CreateAggression(mo: *mut mobj_t) -> bool {
    // SAFETY: see above
    unsafe {
        if !(*mo).target.is_null() && (*(*mo).target).health > 0.0 {
            return false;
        }

        let info = (*mo).info;

        // pick a block in blockmap to check
        let bdx = P_RandomNegPos() / 17;
        let bdy = P_RandomNegPos() / 17;

        let mut block_x = BLOCKMAP_GET_X((*mo).x) + bdx;
        // As in C++, this is not BLOCKMAP_GET_Y, see bug 47.
        let mut block_y = BLOCKMAP_GET_X((*mo).y) + bdy;

        block_x = (block_x + bmap_width).abs() % bmap_width;
        block_y = (block_y + bmap_height).abs() % bmap_height;

        let bnum = block_y * bmap_width + block_x;

        let mut next = *bmap_things.add(bnum as usize);

        while !next.is_null() {
            let other = next;
            next = (*other).bnext;

            let other_info = (*other).info;

            if (*other_info).extendedflags & EF_MONSTER == 0 || (*other).health <= 0.0 {
                continue;
            }

            if other == mo {
                continue;
            }

            if other_info == info {
                if (*other_info).extendedflags & EF_DISLOYALTYPE == 0 {
                    continue;
                }

                // Type the same and it can't hurt own kind - not good.
                if (*other_info).extendedflags & EF_OWNATTACKHURTS == 0 {
                    continue;
                }
            }

            // don't attack a friend if we cannot hurt them.
            // -AJA- I'm assuming that even friends will 'infight'.
            if (*info).side & (*other_info).side != 0
                && (*other_info).hyperflags & (HF_SIDEIMMUNE | HF_ULTRALOYAL) != 0
            {
                continue;
            }

            // POTENTIAL TARGET

            // fairly low chance of trying it, in case this block
            // contains many monsters (spread the love)
            if P_Random() > 99 {
                continue;
            }

            // sight check is expensive, do it last
            if !P_CheckSight(mo, other) {
                continue;
            }

            // OK, you got me
            mobj_t::SetTarget(mo, other);

            debug!(
                "Created aggression : {} --> {}",
                type_name(info),
                type_name(other_info)
            );

            if !(*info).seesound.is_null() {
                start_sound(mo, (*info).seesound, SfxFlags(info));
            }

            if (*info).chase_state != S_NULL {
                P_SetMobjStateDeferred(mo, (*info).chase_state, 0);
            }

            return true;
        }

        false
    }
}

/// Standard Lookout procedure
///
/// -ACB- 1998/08/22
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActStandardLook(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let info = (*object).info;
        let mut targ: *mut mobj_t = ptr::null_mut();

        (*object).threshold = 0; // any shot will wake up

        let targ_pnum = (*(*(*object).subsector).sector).sound_player;

        if (0..MAXPLAYERS as c_int).contains(&targ_pnum) && !players[targ_pnum as usize].is_null() {
            targ = (*players[targ_pnum as usize]).mo;
        }

        // -AJA- 2004/09/02: ignore the sound of a friend
        // FIXME: maybe wake up and support that player ??
        if !targ.is_null() && (*targ).side & (*object).side != 0 {
            targ = ptr::null_mut();
        }

        if (*object).flags & MF_STEALTH != 0 {
            (*object).vis_target = VISIBLE;
        }

        if bridge_aggression() != 0 && (CreateAggression(object) || CreateAggression(object)) {
            return;
        }

        if !targ.is_null() && (*targ).flags & MF_SHOOTABLE != 0 {
            mobj_t::SetTarget(object, targ);

            if (*object).flags & MF_AMBUSH != 0
                && !P_CheckSight(object, (*object).target)
                && !P_LookForPlayers(object, (*info).sight_angle)
            {
                return;
            }
        } else if !P_LookForPlayers(object, (*info).sight_angle) {
            return;
        }

        if !(*info).seesound.is_null() {
            start_sound(object, (*info).seesound, SfxFlags(info));
        }

        // -AJA- this will remove objects which have no chase states.
        // For compatibility with original DOOM.
        P_SetMobjStateDeferred(object, (*info).chase_state, 0);
    }
}

/// Player Support Lookout procedure
///
/// -ACB- 1998/09/05
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActPlayerSupportLook(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let info = (*object).info;

        (*object).threshold = 0; // any shot will wake up

        if (*object).flags & MF_STEALTH != 0 {
            (*object).vis_target = VISIBLE;
        }

        if (*object).supportobj.is_null() {
            if !P_ActLookForTargets(object) {
                return;
            }

            // -AJA- 2004/09/02: join the player's side
            if (*object).side == 0 {
                (*object).side = (*(*object).target).side;
            }

            if !(*info).seesound.is_null() {
                start_sound(object, (*info).seesound, SfxFlags(info));
            }
        }

        if (*info).meander_state != S_NULL {
            P_SetMobjStateDeferred(object, (*info).meander_state, 0);
        }
    }
}

/// Used by the three functions below.
unsafe fn turn_to_movedir(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // turn towards movement direction if not there yet
        if (*object).movedir < 8 {
            (*object).angle &= 7 << 29;
            let delta = (*object)
                .angle
                .wrapping_sub(((*object).movedir as angle_t) << 29)
                as c_int;

            if delta > 0 {
                (*object).angle = (*object).angle.wrapping_sub(ANG45);
            } else if delta < 0 {
                (*object).angle = (*object).angle.wrapping_add(ANG45);
            }
        }
    }
}

/// Used by the three functions below.
unsafe fn move_or_turn(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*object).movecount -= 1;

        if (*object).movecount < 0 || !P_Move(object, false) {
            P_NewChaseDir(object);
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActStandardMeander(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*object).threshold = 0; // any shot will wake up

        // move within supporting distance of player
        move_or_turn(object);

        turn_to_movedir(object);
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActPlayerSupportMeander(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*object).threshold = 0; // any shot will wake up

        // move within supporting distance of player
        move_or_turn(object);

        turn_to_movedir(object);

        //
        // we have now meandered, now check for a support object, if we don't
        // look for one and return; else look for targets to take out, if we
        // find one, go for the chase.
        //
        /*  if (!object->supportobj)
        {
        P_ActPlayerSupportLook(object);
        return;
        } */

        P_ActLookForTargets(object);
    }
}

/// Standard AI Chase Procedure
///
/// -ACB- 1998/08/22 Procedure Written
/// -ACB- 1998/09/05 Added Support Object Check
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActStandardChase(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let info = (*object).info;

        if (*object).reactiontime != 0 {
            (*object).reactiontime -= 1;
        }

        // object has a pain threshold, while this is true, reduce it. while
        // the threshold is true, the object will remain intent on its target.
        if (*object).threshold != 0 {
            if (*object).target.is_null() || (*(*object).target).health <= 0.0 {
                (*object).threshold = 0;
            } else {
                (*object).threshold -= 1;
            }
        }

        // A Chasing Stealth Creature becomes less visible
        if (*object).flags & MF_STEALTH != 0 {
            (*object).vis_target = INVISIBLE;
        }

        turn_to_movedir(object);

        if (*object).target.is_null() || (*(*object).target).flags & MF_SHOOTABLE == 0 {
            if P_ActLookForTargets(object) {
                return;
            }

            // -ACB- 1998/09/06 Target is not relevant: NULLify.
            mobj_t::SetTarget(object, ptr::null_mut());

            P_SetMobjStateDeferred(object, (*info).idle_state, 0);
            return;
        }

        // do not attack twice in a row
        if (*object).flags & MF_JUSTATTACKED != 0 {
            (*object).flags &= !MF_JUSTATTACKED;

            // -KM- 1998/12/16 Nightmare mode set the fast parm.
            if !level_flags.fastparm {
                P_NewChaseDir(object);
            }

            return;
        }

        let sound = (*info).attacksound;

        // check for melee attack
        if (*info).melee_state != S_NULL && DecideMeleeAttack(object, (*info).closecombat) {
            if !sound.is_null() {
                start_sound(object, sound, 0);
            }

            P_SetMobjStateDeferred(object, (*info).melee_state, 0);
            return;
        }

        // check for missile attack
        // -KM- 1998/12/16 Nightmare set the fastparm.
        if (*info).missile_state != S_NULL
            && (level_flags.fastparm || (*object).movecount == 0)
            && DecideRangeAttack(object)
        {
            P_SetMobjStateDeferred(object, (*info).missile_state, 0);
            (*object).flags |= MF_JUSTATTACKED;
            return;
        }

        // possibly choose another target
        // -ACB- 1998/09/05 Object->support->object check, go for new targets
        if !P_CheckSight(object, (*object).target)
            && (*object).threshold == 0
            && P_ActLookForTargets(object)
        {
            return;
        }

        // chase towards player
        move_or_turn(object);

        // make active sound
        if !(*info).activesound.is_null() && M_Random() < 3 {
            start_sound(object, (*info).activesound, 0);
        }
    }
}

/// Before undertaking the standard chase procedure, the object
/// will check for a nearby corpse and raises one if it exists.
///
/// -ACB- 1998/09/05 Support Check: Raised object supports raiser's supportobj
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActResurrectChase(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let corpse = P_MapFindCorpse(object);

        if !corpse.is_null() {
            (*object).angle = R_PointToAngle((*object).x, (*object).y, (*corpse).x, (*corpse).y);
            if (*(*object).info).res_state != S_NULL {
                P_SetMobjStateDeferred(object, (*(*object).info).res_state, 0);
            }

            // corpses without raise states should be skipped
            SYS_ASSERT!((*(*corpse).info).raise_state != S_NULL);

            P_BringCorpseToLife(corpse);

            // -ACB- 1998/09/05 Support Check: Res creatures to support that object
            if !(*object).supportobj.is_null() {
                mobj_t::SetSupportObj(corpse, (*object).supportobj);
                mobj_t::SetTarget(corpse, (*object).target);
            } else {
                mobj_t::SetSupportObj(corpse, ptr::null_mut());
                mobj_t::SetTarget(corpse, ptr::null_mut());
            }

            // -AJA- Resurrected creatures are on Archvile's side (like MBF)
            (*corpse).side = (*object).side;
            return;
        }

        P_ActStandardChase(object);
    }
}

/// Make a sound and then chase...
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActWalkSoundChase(object: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        if (*(*object).info).walksound.is_null() {
            M_WarnError(
                c"WALKSOUND_CHASE: %s hasn't got a walksound.\n".as_ptr(),
                (*(*object).info).name.data,
            );
            return;
        }

        start_sound(object, (*(*object).info).walksound, 0);
        P_ActStandardChase(object);
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActDie(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Boom/MBF compatibility.

        P_DamageMobj(
            mo,
            ptr::null_mut(),
            ptr::null_mut(),
            (*mo).health + 1.0,
            ptr::null(),
            false,
        );
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActKeenDie(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        P_ActMakeIntoCorpse(mo);

        // see if all other Keens are dead
        let mut cur = mobjlisthead;

        while !cur.is_null() {
            if cur != mo && (*cur).info == (*mo).info && (*cur).health > 0.0 {
                return; // other Keen not dead
            }
            cur = (*cur).next;
        }

        debug!("P_ActKeenDie: ALL DEAD, activating...");

        P_RemoteActivation(
            ptr::null_mut(),
            2,   /* door type */
            666, /* tag */
            0,
            line_Any,
        );
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActCheckMoving(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // -KM- 1999/01/31 Returns a player to spawnstate when not moving.

        let pl = (*mo).player;

        if !pl.is_null() {
            if (*pl).actual_speed < PLAYER_STOPSPEED {
                P_SetMobjStateDeferred(mo, (*(*mo).info).idle_state, 0);

                // we delay a little bit, in order to prevent a loop where
                // CHECK_ACTIVITY jumps to SWIM states (for example) and
                // then CHECK_MOVING jumps right back to IDLE states.
                (*mo).tics = 2;
            }
            return;
        }

        if (*mo).mom.x.abs() < STOPSPEED && (*mo).mom.y.abs() < STOPSPEED {
            (*mo).mom.x = 0.0;
            (*mo).mom.y = 0.0;
            P_SetMobjStateDeferred(mo, (*(*mo).info).idle_state, 0);
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActCheckActivity(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let pl = (*mo).player;

        if pl.is_null() {
            return;
        }

        let st = if (*pl).swimming {
            // enter the SWIM states (if present)
            let swim_st = P_MobjFindLabel((*pl).mo, c"SWIM".as_ptr());

            if swim_st == S_NULL {
                (*(*(*pl).mo).info).chase_state
            } else {
                swim_st
            }
        } else if (*pl).powers[PW_Jetpack as usize] > 0.0 {
            // enter the FLY states (if present)
            P_MobjFindLabel((*pl).mo, c"FLY".as_ptr())
        } else if (*mo).on_ladder >= 0 {
            // enter the CLIMB states (if present)
            P_MobjFindLabel((*pl).mo, c"CLIMB".as_ptr())
        } else {
            /* Otherwise: do nothing */
            S_NULL
        };

        if st != S_NULL {
            P_SetMobjStateDeferred((*pl).mo, st, 0);
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActCheckBlood(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // -KM- 1999/01/31 Part of the extra blood option, makes blood stick around...
        // -AJA- 1999/10/02: ...but not indefinitely.

        if level_flags.more_blood && (*mo).tics >= 0 {
            let val = P_Random();

            // exponential formula
            (*mo).tics = ((val * val * val) >> 18) * TICRATE + TICRATE;
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActJump(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // Jumps to the given label, possibly randomly.
        //
        // Note: nothing to do with monsters physically jumping.

        // `act_jump_info_t` in cpp/ddf/main.h has only the chance
        let chance: *const f32 = action_par(mo);

        if chance.is_null() {
            M_WarnError(
                c"JUMP action used in [%s] without a label !\n".as_ptr(),
                (*(*mo).info).name.data,
            );
            return;
        }

        SYS_ASSERT!(*chance >= 0.0);
        SYS_ASSERT!(*chance <= 1.0);

        if P_RandomTest(*chance) {
            let jumpstate = (*(*mo).state).jumpstate;

            (*mo).next_state = if jumpstate == S_NULL {
                ptr::null()
            } else {
                states.add(jumpstate as usize)
            };
        }
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActSetInvuln(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*mo).hyperflags |= HF_INVULNERABLE;
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActClearInvuln(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*mo).hyperflags &= !HF_INVULNERABLE;
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ActBecome(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        let r#become: *mut act_become_info_t = action_par(mo);

        if r#become.is_null() {
            I_Error(&format!(
                "BECOME action used in [{}] without arguments!\n",
                type_name((*mo).info)
            ));
        }

        if (*r#become).info.is_null() {
            (*r#become).info = bridge_mobjtype((*r#become).info_ref.data);
            SYS_ASSERT!(!(*r#become).info.is_null()); // lookup should be OK (fatal error if not found)
        }

        // DO THE DEED !!

        P_UnsetThingPosition(mo);
        {
            let info = (*r#become).info;
            (*mo).info = info;

            (*mo).radius = (*info).radius;
            (*mo).height = (*info).height;
            (*mo).speed = (*info).speed
                * if level_flags.fastparm {
                    (*info).fast
                } else {
                    1.0
                };

            // Note: health is not changed

            (*mo).flags = (*info).flags;
            (*mo).extendedflags = (*info).extendedflags;
            (*mo).hyperflags = (*info).hyperflags;

            (*mo).vis_target = (*info).translucency;
            (*mo).currentattack = ptr::null();
            (*mo).model_skin = (*info).model_skin;
            (*mo).model_last_frame = -1;

            // handle dynamic lights
            {
                let dinfo = (*info).dlight[0];

                if dinfo.r#type != DLITE_None {
                    (*mo).dlight.target = dinfo.radius;
                    (*mo).dlight.color = dinfo.colour;

                    // make renderer re-create shader info
                    // FIXME: delete mo->dlight.shader;
                    (*mo).dlight.shader = ptr::null_mut();
                }
            }
        }
        P_SetThingPosition(mo);

        let start = &(*r#become).start;
        let state = P_MobjFindLabel(mo, start.label.data);
        if state == S_NULL {
            I_Error(&format!(
                "BECOME action: frame '{}' in [{}] not found!\n",
                text(start.label.data),
                type_name((*mo).info)
            ));
        }

        P_SetMobjStateDeferred(mo, state + start.offset, 0);
    }
}

/// -AJA- 1999/08/08: New attack flag FORCEAIM, which fixes chainsaw.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_PlayerAttack(p_obj: *mut mobj_t, attack: *const atkdef_c) {
    // SAFETY: see above
    unsafe {
        SYS_ASSERT!(!attack.is_null());

        (*p_obj).currentattack = attack;

        let range = attack_range(attack);

        // see which target is to be aimed at
        let target = P_MapTargetAutoAim(
            p_obj,
            (*p_obj).angle,
            range,
            (*attack).flags & AF_ForceAim != 0,
        );

        mobj_t::SetTarget(p_obj, target);

        if (*attack).flags & AF_FaceTarget != 0 {
            P_ActFaceTarget(p_obj);
        }

        P_DoAttack(p_obj);
    }
}
