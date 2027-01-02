//! EDGE Thinker & Ticker Code
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_tick.cc`.

// -ACB- 1998/09/14 Removed P_AllocateThinker: UNUSED
//
// -AJA- 1999/11/06: Changed from ring (thinkercap) to list.
//
// -ES- 2000/02/14: Removed thinker system.

#![allow(non_snake_case, non_upper_case_globals)]

use std::ffi::c_int;

use crate::play::constants::{FLO_UNUSED, TICRATE, ga_intermission, ga_nothing};
use crate::play::cpp::{
    consoleplayer, exittime, gameaction, menuactive, netgame, paused, players,
    rts_menuactive,
};
use crate::play::e_player::MAXPLAYERS;
use crate::play::p_forces::P_RunForces;
use crate::play::p_lights::{P_RunAmbientSFX, P_RunLights};
use crate::play::p_mobj::{P_MobjItemRespawn, P_RunMobjThinkers};
use crate::play::p_plane::{P_RunActivePlanes, P_RunActiveSliders};
use crate::play::p_spec::P_UpdateSpecials;
use crate::play::p_user::P_PlayerThink;
use crate::play::rad_trig::RAD_RunTriggers;

// `gameaction_e` in cpp/src/g_game.h

/// Tics in game play for par.  Only used by the main thread, as all global
/// variables of the simulation.
#[unsafe(no_mangle)]
pub static mut leveltime: c_int = 0;

#[unsafe(no_mangle)]
pub static mut fast_forward_active: bool = false;

/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_Ticker() {
    // SAFETY: only the main thread plays, and the players exist
    unsafe {
        if paused {
            return;
        }

        // pause if in menu and at least one tic has been run
        if !netgame
            && (menuactive || rts_menuactive)
            && (*players[consoleplayer as usize]).viewz != FLO_UNUSED
        {
            return;
        }

        for pnum in 0..MAXPLAYERS {
            let player = players[pnum];
            if !player.is_null() {
                P_PlayerThink(player);
            }
        }

        RAD_RunTriggers();

        P_RunForces();
        P_RunMobjThinkers();
        P_RunLights();
        P_RunActivePlanes();
        P_RunActiveSliders();
        P_RunAmbientSFX();

        P_UpdateSpecials();
        P_MobjItemRespawn();

        // for par times
        leveltime += 1;

        if leveltime >= exittime && gameaction == ga_nothing {
            gameaction = ga_intermission;
        }
    }
}

/// # Safety
///
/// The level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_HubFastForward() {
    // SAFETY: as in `P_Ticker`
    unsafe {
        fast_forward_active = true;

        // close doors
        for _ in 0..TICRATE * 8 {
            P_RunActivePlanes();
            P_RunActiveSliders();
        }

        for _ in 0..TICRATE / 3 {
            P_Ticker();
        }

        fast_forward_active = false;
    }
}
