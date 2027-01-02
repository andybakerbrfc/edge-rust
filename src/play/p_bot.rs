//! EDGE: DeathMatch Bots
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_bot.cc`.  Debug messages which were turned off are
//! left out.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::ffi::{c_char, c_int, c_void};
use std::ptr;

use crate::bridge::I_Error;
use crate::m_math::{M_ATan, M_Cos, M_Sin, angle_t};
use crate::play::SYS_ASSERT;
use crate::play::constants::{
    ANG45, ANG90, ANG270, BT_ATTACK, BT_USE, BT_WEAPONMASK, BT_WEAPONSHIFT, EBT_SECONDATK,
    GS_LEVEL, MLF_TwoSided, PFL_Bot,
};
use crate::play::cpp::{deathmatch, gamestate, numplayers};
use crate::play::ddf::attack::{
    ATK_CLOSECOMBAT, ATK_PROJECTILE, ATK_SHOT, ATK_SMARTPROJECTILE, ATK_SPAWNER, ATK_TRIPLESPAWNER,
};
use crate::play::ddf::thing::{
    AM_NoAmmo, BENEFIT_Ammo, BENEFIT_Armour, BENEFIT_Health, BENEFIT_Powerup, BENEFIT_Weapon,
    EF_MONSTER, MF_DROPPED, MF_SHOOTABLE, MF_SPECIAL, PW_AcidSuit, PW_Berserk, PW_Invulnerable,
    PW_PartInvis, benefit_t,
};
use crate::play::e_player::{MAXWEAPONS, player_t, playerammo_t, playerweapon_t, ticcmd_t};
use crate::play::p_blockmap::{P_PathTraverse, PT_ADDLINES, PT_ADDTHINGS, intercept_t};
use crate::play::p_maputl::P_ApproxSlope;
use crate::play::p_mobj::{mobj_t, mobjlisthead};
use crate::play::p_sight::P_CheckSight;
use crate::play::r_misc::R_PointToAngle;
use crate::random::M_Random;

/// This describes what action the bot wants to do.
/// It will be translated to a ticcmd_t by P_BotPlayerBuilder.
struct botcmd_t {
    move_speed: c_int,
    move_angle: angle_t,

    /// Object which we want to face, NULL if none
    face_mobj: *mut mobj_t,

    /// The weapon we want to use. -1 if the current one is fine.
    new_weapon: c_int,

    attack: bool,
    second_attack: bool,
    r#use: bool,
    jump: bool,
}

impl botcmd_t {
    const EMPTY: Self = Self {
        move_speed: 0,
        move_angle: 0,
        face_mobj: ptr::null_mut(),
        new_weapon: -1,
        attack: false,
        second_attack: false,
        r#use: false,
        jump: false,
    };
}

struct bot_t {
    pl: *mut player_t,

    confidence: c_int,
    patience: c_int,

    angle: angle_t,

    weapon_count: c_int,
    move_count: c_int,
    use_count: c_int,

    /// last position, to check if we actually moved
    last_x: f32,
    last_y: f32,

    strafedir: angle_t,

    cmd: botcmd_t,
}

/// range is 0 to 2
#[unsafe(no_mangle)]
pub static mut bot_skill: c_int = 1;

static strafe_chances: [c_int; 3] = [128, 192, 256];
static attack_chances: [c_int; 3] = [32, 64, 160];
static move_speeds: [c_int; 3] = [36, 45, 50];

/// What `BOT_LineOfSight` looks for and finds.  These were global variables in
/// C++: `looking_bot`, `lkbot_target` and `lkbot_score`.
struct look_t {
    bot: *const bot_t,
    target: *mut mobj_t,
    score: c_int,
}

// All unsafe functions below have the same condition.
//
// # Safety
//
// The level must be loaded.  The bot must have a player with an object, and all
// other pointers must be valid.

unsafe fn BOT_SetTarget(bot: *mut bot_t, target: *mut mobj_t) {
    // SAFETY: see above
    unsafe { mobj_t::SetTarget((*(*bot).pl).mo, target) }
}

unsafe fn BOT_HasWeapon(bot: *const bot_t, benefit: *const benefit_t) -> bool {
    // SAFETY: see above
    unsafe {
        let weapons = (*(*bot).pl).weapons;
        weapons
            .iter()
            .any(|weapon| weapon.owned && weapon.info == (*benefit).sub.weap)
    }
}

/// The type of ammo of a weapon of the player.
unsafe fn first_ammo(p: *const player_t, wp_num: c_int) -> c_int {
    // SAFETY: see above
    unsafe {
        let weapon = (&raw const (*p).weapons)
            .cast::<playerweapon_t>()
            .offset(wp_num as isize);
        (*(*weapon).info).ammo[0]
    }
}

unsafe fn BOT_MeleeWeapon(bot: *const bot_t) -> bool {
    // SAFETY: see above
    unsafe {
        let pl = (*bot).pl;
        let wp_num = if (*pl).pending_wp >= 0 {
            (*pl).pending_wp
        } else {
            (*pl).ready_wp
        };

        first_ammo(pl, wp_num) == AM_NoAmmo
    }
}

unsafe fn BOT_NewChaseDir(bot: *mut bot_t, move_ok: bool) {
    // SAFETY: see above
    unsafe {
        let mo = (*(*bot).pl).mo;

        // FIXME: This is not very intelligent...
        let r = M_Random();

        let towards = |other: *mut mobj_t| R_PointToAngle((*mo).x, (*mo).y, (*other).x, (*other).y);

        if !(*mo).target.is_null() && r % 3 == 0 {
            (*bot).angle = towards((*mo).target);
        } else if !(*mo).supportobj.is_null() && r % 3 == 1 {
            (*bot).angle = towards((*mo).supportobj);
        } else if move_ok {
            let diff = (r - M_Random()) as angle_t;

            (*bot).angle = (*bot).angle.wrapping_add(diff << 21);
        } else {
            (*bot).angle = (r as angle_t) << 24;
        }
    }
}

unsafe fn BOT_Confidence(bot: *mut bot_t) {
    // SAFETY: see above
    unsafe {
        let p = (*bot).pl;
        let mo = (*p).mo;
        let spawnhealth = (*(*mo).info).spawnhealth;

        (*bot).confidence = 0;

        if (*p).powers[PW_Invulnerable as usize] != 0.0 {
            (*bot).confidence = 1;
        } else if (*mo).health < spawnhealth / 3.0 {
            (*bot).confidence = -1;
        } else if (*mo).health > spawnhealth * 3.0 / 4.0 && !BOT_MeleeWeapon(bot) {
            let ammo = first_ammo(p, (*p).ready_wp);

            // As in C++, this reads the field before `ammo` if the bot still has
            // a weapon without ammo while it changes to another one, see bug 44.
            let ammo = *(&raw const (*p).ammo)
                .cast::<playerammo_t>()
                .offset(ammo as isize);

            if ammo.num > ammo.max / 2 {
                (*bot).confidence = 1;
            }
        }
    }
}

unsafe fn BOT_EvaluateWeapon(bot: *const bot_t, w_num: c_int) -> c_int {
    // SAFETY: see above
    unsafe {
        let p = (*bot).pl;
        let wp = (*p).weapons[w_num as usize];

        // don't have this weapon
        if !wp.owned {
            return c_int::MIN;
        }

        let weapon = wp.info;
        SYS_ASSERT!(!weapon.is_null());

        let attack = (*weapon).attack[0];
        if attack.is_null() {
            return c_int::MIN;
        }

        // Don't have enough ammo
        if (*weapon).ammo[0] != AM_NoAmmo
            && (*p).ammo[(*weapon).ammo[0] as usize].num < (*weapon).ammopershot[0]
        {
            return c_int::MIN;
        }

        let mut value = 64.0 * (*attack).damage.nominal;

        match (*attack).attackstyle {
            ATK_CLOSECOMBAT => {
                if (*p).powers[PW_Berserk as usize] != 0.0 {
                    value /= 10.0;
                } else {
                    value /= 20.0;
                }
            }

            style @ (ATK_SMARTPROJECTILE | ATK_PROJECTILE) => {
                if style == ATK_SMARTPROJECTILE {
                    value *= 2.0;
                }
                value += 256.0 * (*(*attack).atk_mobj).explode_damage.nominal;
                value *= (*(*attack).atk_mobj).speed / 20.0;
            }

            ATK_SPAWNER => value *= 2.0,

            ATK_TRIPLESPAWNER => value *= 6.0,

            ATK_SHOT => value *= (*attack).count as f32,

            _ => {} // do nothing ??
        }

        value -= ((*weapon).ammopershot[0] * 8) as f32;

        if w_num == (*p).ready_wp || w_num == (*p).pending_wp {
            value += 1024.0;
        }

        value += ((M_Random() - 128) * 16) as f32;

        value as c_int
    }
}

unsafe fn BOT_EvaluateItem(bot: *const bot_t, mo: *const mobj_t) -> c_int {
    let mut score = 0;

    // SAFETY: see above
    unsafe {
        let pl = (*bot).pl;

        let mut list: *const benefit_t = (*(*mo).info).pickup_benefits;
        while !list.is_null() {
            match (*list).r#type {
                BENEFIT_Weapon => {
                    if !BOT_HasWeapon(bot, list) {
                        score += 50;
                    } else if numplayers > 1 && deathmatch != 2 && (*mo).flags & MF_DROPPED == 0 {
                        // cannot pick up in CO-OP or OLD DeathMatch
                        score = -999;
                    }
                }

                BENEFIT_Ammo => {
                    let ammo = (*list).sub.r#type;
                    if ammo != AM_NoAmmo {
                        let ammo = (*pl).ammo[ammo as usize];
                        if ammo.num < ammo.max {
                            score += 10;
                        }
                    }
                }

                BENEFIT_Health => {
                    if (*bot).confidence < 0 {
                        score = score + 40 + (*list).amount as c_int;
                    } else if (*pl).health < (*list).limit {
                        score += 20;
                    }
                }

                BENEFIT_Armour => score = score + 5 + (*list).amount as c_int / 10,

                BENEFIT_Powerup => match (*list).sub.r#type {
                    PW_Invulnerable => score = 18,
                    PW_PartInvis => score = 14,
                    PW_Berserk => score = 12,
                    PW_AcidSuit => score = 11,

                    _ => {}
                },

                _ => {}
            }
            list = (*list).next;
        }
    }

    score
}

/// `dataptr` is a `look_t`.
unsafe extern "C" fn PTR_BotLook(r#in: *mut intercept_t, dataptr: *mut c_void) -> bool {
    // SAFETY: see above
    unsafe {
        let look = dataptr.cast::<look_t>();

        if !(*r#in).line.is_null() {
            let ld = (*r#in).line;

            if (*ld).flags & MLF_TwoSided == 0 {
                return false; // stop
            }

            // Crosses a two sided line.
            // A two sided line will restrict
            // the possible target ranges.
            // -AJA- 1999/07/19: Gaps are now stored in line_t.

            if (*ld).gap_num == 0 {
                return false; // stop
            }

            if ((*(*ld).frontsector).f_h - (*(*ld).backsector).f_h).abs() > 24.0 {
                return false;
            }

            return true; // sight continues
        }

        let mo = (*r#in).thing;

        SYS_ASSERT!(!mo.is_null());

        if (*mo).flags & MF_SPECIAL == 0 {
            return true; // has to be able to be got
        }

        if (*mo).health <= 0.0 {
            return true; // already been picked up
        }

        let score = BOT_EvaluateItem((*look).bot, mo);

        if score <= 0 {
            return true;
        }

        if (*look).target.is_null() || score > (*look).score {
            (*look).target = mo;
            (*look).score = score;
        }
    }

    false // found something
}

unsafe fn BOT_LineOfSight(bot: *const bot_t, angle: angle_t) -> look_t {
    let mut look = look_t {
        bot,
        target: ptr::null_mut(),
        score: 0,
    };

    // SAFETY: see above
    unsafe {
        let x1 = (*(*(*bot).pl).mo).x;
        let y1 = (*(*(*bot).pl).mo).y;
        let x2 = x1 + 1024.0 * M_Cos(angle);
        let y2 = y1 + 1024.0 * M_Sin(angle);

        P_PathTraverse(
            x1,
            y1,
            x2,
            y2,
            PT_ADDLINES | PT_ADDTHINGS,
            PTR_BotLook,
            (&raw mut look).cast(),
        );
    }

    look
}

/// Finds items for the bot to get.
unsafe fn BOT_LookForItems(bot: *mut bot_t) -> bool {
    let mut best_item: *mut mobj_t = ptr::null_mut();
    let mut best_score = 0;

    // SAFETY: see above
    unsafe {
        // If we are confident, hunt more than gather.
        let search = if (*bot).confidence > 0 { 1 } else { 6 };

        // Find some stuff!
        for i in -search..=search {
            let diff = ((ANG45 / 4) as c_int * i) as angle_t;

            let look = BOT_LineOfSight(bot, (*bot).angle.wrapping_add(diff));

            if !look.target.is_null() && (best_item.is_null() || look.score > best_score) {
                best_item = look.target;
                best_score = look.score;
            }
        }

        if !best_item.is_null() {
            BOT_SetTarget(bot, best_item);

            return true;
        }
    }

    false
}

/// Based on P_LookForTargets from p_enemy.c
unsafe fn BOT_LookForEnemies(bot: *mut bot_t) -> bool {
    // SAFETY: see above
    unsafe {
        let we = (*(*bot).pl).mo;

        let mut next = mobjlisthead;
        while !next.is_null() {
            let them = next;
            next = (*them).next;

            if (*them).flags & MF_SHOOTABLE == 0 {
                continue;
            }

            if them == we {
                continue;
            }

            // only target monsters or players (not barrels)
            if (*them).extendedflags & EF_MONSTER == 0 && (*them).player.is_null() {
                continue;
            }

            let same_side = (*them).side & (*we).side != 0;

            if !(*them).player.is_null()
                && same_side
                && (*we).supportobj.is_null()
                && (*them).supportobj != we
            {
                // As in C++, a bot which sees a player without a support object
                // gets none, see bug 43.
                if (!(*them).supportobj.is_null() && P_CheckSight(we, (*them).supportobj))
                    || P_CheckSight(we, them)
                {
                    mobj_t::SetSupportObj(we, (*them).supportobj);
                    return true;
                }
            }

            // The following must be true to justify that you attack a target:
            // 1. The target may not be yourself or your support obj.
            // 2. The target must either want to attack you, or be on a different side
            // 3. The target may not have the same supportobj as you.
            // 4. You must be able to see and shoot the target.

            if (!same_side || (!(*them).target.is_null() && (*them).target == we))
                && P_CheckSight(we, them)
            {
                BOT_SetTarget(bot, them);
                return true;
            }
        }
    }

    false
}

unsafe fn BOT_SelectWeapon(bot: *mut bot_t) {
    // SAFETY: see above
    unsafe {
        let pl = (*bot).pl;
        let mut best = (*pl).ready_wp;
        let mut best_val = c_int::MIN;

        for i in 0..MAXWEAPONS as c_int {
            let val = BOT_EvaluateWeapon(bot, i);

            if val > best_val {
                best = i;
                best_val = val;
            }
        }

        if best != (*pl).ready_wp && best != (*pl).pending_wp {
            (*bot).cmd.new_weapon = best;
        }
    }
}

unsafe fn BOT_Move(bot: *mut bot_t) {
    // SAFETY: see above
    unsafe {
        (*bot).cmd.move_speed = move_speeds[bot_skill as usize];
        (*bot).cmd.move_angle = (*bot).angle.wrapping_add((*bot).strafedir);
    }
}

unsafe fn BOT_Chase(bot: *mut bot_t, seetarget: bool, move_ok: bool) {
    // SAFETY: see above
    unsafe {
        let mo = (*(*bot).pl).mo;
        let target = (*mo).target;

        // Got a special (item) target?
        if (*target).flags & MF_SPECIAL != 0 {
            // have we stopped needed it? (maybe it is old DM and we
            // picked up the weapon).
            if BOT_EvaluateItem(bot, target) <= 0 {
                BOT_SetTarget(bot, ptr::null_mut());
                return;
            }

            // If there is a wall or something in the way, pick a new direction.
            //
            // (C++ had another branch, to move in the direction of the item if
            // only move_count < 0.  It was never used.)
            if !move_ok || (*bot).move_count < 0 {
                if seetarget && move_ok {
                    (*bot).cmd.face_mobj = target;
                }

                (*bot).angle = R_PointToAngle((*mo).x, (*mo).y, (*target).x, (*target).y);
                (*bot).strafedir = 0;
                (*bot).move_count = 10 + (M_Random() & 31);

                if !move_ok {
                    let r = M_Random();

                    if r < 10 {
                        (*bot).angle = (M_Random() as angle_t) << 24;
                    } else if r < 60 {
                        (*bot).strafedir = ANG90;
                    } else if r < 110 {
                        (*bot).strafedir = ANG270;
                    }
                }
            }

            BOT_Move(bot);
            return;
        }

        // Target can be killed.
        if (*target).flags & MF_SHOOTABLE != 0 {
            // Can see a target,
            if seetarget {
                // So face it,
                (*bot).angle = R_PointToAngle((*mo).x, (*mo).y, (*target).x, (*target).y);

                (*bot).cmd.face_mobj = target;
                // Shoot it,
                (*bot).cmd.attack = M_Random() < attack_chances[bot_skill as usize];

                if (*bot).move_count < 0 {
                    (*bot).move_count = 20 + (M_Random() & 63);
                    (*bot).strafedir = 0;

                    if BOT_MeleeWeapon(bot) {
                        // run directly toward target
                    } else if M_Random() < strafe_chances[bot_skill as usize] {
                        // strafe it.
                        (*bot).strafedir = ((M_Random() % 5 - 2) * ANG45 as c_int) as angle_t;
                    }
                }
            }

            // chase towards target
            if (*bot).move_count < 0 || !move_ok {
                BOT_NewChaseDir(bot, move_ok);

                (*bot).move_count = 10 + (M_Random() & 31);
                (*bot).strafedir = 0;
            }

            BOT_Move(bot);
            return;
        }

        // Target died
        BOT_SetTarget(bot, ptr::null_mut());
    }
}

unsafe fn BOT_Think(bot: *mut bot_t) {
    // SAFETY: see above
    unsafe {
        SYS_ASSERT!(!(*bot).pl.is_null());
        SYS_ASSERT!(!(*(*bot).pl).mo.is_null());

        let mo = (*(*bot).pl).mo;

        // press USE button sometimes (open doors, respawn)
        (*bot).use_count -= 1;
        if (*bot).use_count < 0 {
            (*bot).cmd.r#use = true;
            (*bot).use_count = 30 + M_Random() / 2;
        }

        // Dead?
        if (*mo).health <= 0.0 {
            return;
        }

        BOT_Confidence(bot);

        let move_dx = (*bot).last_x - (*mo).x;
        let move_dy = (*bot).last_y - (*mo).y;

        (*bot).last_x = (*mo).x;
        (*bot).last_y = (*mo).y;

        let move_ok = f64::from(move_dx * move_dx + move_dy * move_dy) > 0.2;

        // Check if we can see the target
        let mut seetarget = !(*mo).target.is_null() && P_CheckSight(mo, (*mo).target);

        // Select a suitable weapon
        if (*bot).confidence <= 0 {
            (*bot).weapon_count -= 1;
            if (*bot).weapon_count < 0 {
                BOT_SelectWeapon(bot);
                (*bot).weapon_count = 30 + (M_Random() & 31) * 4;
            }
        }

        (*bot).patience -= 1;
        (*bot).move_count -= 1;

        // Look for enemies
        // If we aren't confident, gather more than fight.
        if !seetarget && (*bot).patience < 0 && (*bot).confidence >= 0 {
            seetarget = BOT_LookForEnemies(bot);

            if !(*mo).target.is_null() {
                (*bot).patience = 20 + (M_Random() & 31) * 4;
            }
        }

        // Can't see a target || don't have a suitable weapon to take it out with?
        if !seetarget && (*bot).patience < 0 {
            seetarget = BOT_LookForItems(bot);

            if !(*mo).target.is_null() {
                (*bot).patience = 30 + (M_Random() & 31) * 8;
            }
        }

        if !(*mo).target.is_null() {
            BOT_Chase(bot, seetarget, move_ok);
        } else {
            // Wander around.
            if !move_ok || (*bot).move_count < 0 {
                BOT_NewChaseDir(bot, move_ok);

                (*bot).move_count = 10 + (M_Random() & 31);
                (*bot).strafedir = 0;
            }

            BOT_Move(bot);
        }
    }
}

/// Reads the botcmd_t, converts it to ticcmd_t and stores the result in dest.
unsafe fn BOT_ConvertToTiccmd(bot: *const bot_t, dest: &mut ticcmd_t) {
    // SAFETY: see above
    unsafe {
        let src = &(*bot).cmd;
        let mo = (*(*bot).pl).mo;

        if src.attack {
            dest.buttons |= BT_ATTACK;
        }
        if src.second_attack {
            dest.extbuttons |= EBT_SECONDATK;
        }
        if src.r#use {
            dest.buttons |= BT_USE;
        }
        if src.new_weapon != -1 {
            dest.buttons |= (src.new_weapon << BT_WEAPONSHIFT) as u8 & BT_WEAPONMASK;
        }

        dest.player_idx = (*(*bot).pl).pnum as i16;

        let mut new_angle = (*bot).angle;
        let mut new_slope = 0.0;

        if !src.face_mobj.is_null() {
            let dx = (*src.face_mobj).x - (*mo).x;
            let dy = (*src.face_mobj).y - (*mo).y;
            let dz = (*src.face_mobj).z - (*mo).z;

            new_angle = R_PointToAngle(0.0, 0.0, dx, dy);
            new_slope = P_ApproxSlope(dx, dy, dz);
        }

        dest.angleturn = ((*mo).angle.wrapping_sub(new_angle) >> 16) as i16;
        dest.mlookturn = (M_ATan(new_slope).wrapping_sub((*mo).vertangle) >> 16) as i16;

        dest.forwardmove = 0;
        dest.sidemove = 0;
        dest.upwardmove = 0;

        if src.move_speed != 0 {
            // set a to the angle relative the player.
            let a = src.move_angle.wrapping_sub(new_angle);

            let fm = M_Cos(a) * src.move_speed as f32;
            let sm = M_Sin(a) * src.move_speed as f32;

            dest.forwardmove = fm as c_int as i8;
            dest.sidemove = sm as c_int as i8;
        }

        if src.jump {
            dest.upwardmove = 0x20;
        }
    }
}

//----------------------------------------------------------------------------

/// Makes the commands of a bot.  `data` is its `bot_t`.
unsafe extern "C" fn P_BotPlayerBuilder(
    _p: *const player_t,
    data: *mut c_void,
    cmd: *mut ticcmd_t,
) {
    // SAFETY: see above
    unsafe {
        let mut new_cmd = ticcmd_t {
            angleturn: 0,
            mlookturn: 0,
            consistency: 0,
            player_idx: 0,
            forwardmove: 0,
            sidemove: 0,
            upwardmove: 0,
            buttons: 0,
            extbuttons: 0,
            chatchar: 0,
            unused2: 0,
            unused3: 0,
        };
        *cmd = new_cmd;

        if gamestate != GS_LEVEL {
            return;
        }

        let bot = data.cast::<bot_t>();
        SYS_ASSERT!(!bot.is_null());

        (*bot).cmd = botcmd_t::EMPTY;

        BOT_Think(bot);
        BOT_ConvertToTiccmd(bot, &mut new_cmd);
        *cmd = new_cmd;
    }
}

/// Converts the player (which should be empty, i.e. neither a network
/// or console player) to a bot.  Recreate is true for bot players
/// loaded from a savegame.
///
/// # Safety
///
/// The player must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_BotCreate(p: *mut player_t, recreate: bool) {
    let bot = Box::into_raw(Box::new(bot_t {
        pl: p,
        confidence: 0,
        patience: 0,
        angle: 0,
        weapon_count: 0,
        move_count: 0,
        use_count: 0,
        last_x: 0.0,
        last_y: 0.0,
        strafedir: 0,
        cmd: botcmd_t::EMPTY,
    }));

    // SAFETY: see above
    unsafe {
        (*p).builder = Some(P_BotPlayerBuilder);
        (*p).build_data = bot.cast();
        (*p).playerflags |= PFL_Bot;

        if !recreate {
            let name = format!("Bot{}\0", (*p).pnum + 1);
            for (i, byte) in name.bytes().enumerate() {
                (*p).playername[i] = byte as c_char;
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn BOT_BeginLevel() {}

/// Done at level shutdown, right after all mobjs have been removed.
/// Erases anything level specific from the bot structs.
#[unsafe(no_mangle)]
pub extern "C" fn BOT_EndLevel() {
    // FIXME bot data never freed
}
