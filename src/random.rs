//! EDGE Random LUT: pseudo-random numbers from a lookup table (was
//! `m_random.cc`).
//!
//! Based on the DOOM source code, Copyright (C) 1993-1996 id Software, Inc.
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

#![allow(non_snake_case, non_upper_case_globals)]

use std::ffi::c_int;
use std::sync::{Mutex, MutexGuard, PoisonError};

#[rustfmt::skip]
static rndtable: [u8; 256] = [
    0, 8, 109, 220, 222, 241, 149, 107, 75, 248, 254, 140, 16, 66, 74, 21,
    211, 47, 80, 242, 154, 27, 205, 128, 161, 89, 77, 36, 95, 110, 85, 48,
    212, 140, 211, 249, 22, 79, 200, 50, 28, 188, 52, 140, 202, 120, 68, 145,
    62, 70, 184, 190, 91, 197, 152, 224, 149, 104, 25, 178, 252, 182, 202, 182,
    141, 197, 4, 81, 181, 242, 145, 42, 39, 227, 156, 198, 225, 193, 219, 93,
    122, 175, 249, 0, 175, 143, 70, 239, 46, 246, 163, 53, 163, 109, 168, 135,
    2, 235, 25, 92, 20, 145, 138, 77, 69, 166, 78, 176, 173, 212, 166, 113,
    94, 161, 41, 50, 239, 49, 111, 164, 70, 60, 2, 37, 171, 75, 136, 156,
    11, 56, 42, 146, 138, 229, 73, 146, 77, 61, 98, 196, 135, 106, 63, 197,
    195, 86, 96, 203, 113, 101, 170, 247, 181, 113, 80, 250, 108, 7, 255, 237,
    129, 226, 79, 107, 112, 166, 103, 241, 24, 223, 239, 120, 198, 58, 60, 82,
    128, 3, 184, 66, 143, 224, 145, 224, 81, 206, 163, 45, 63, 90, 168, 114,
    59, 33, 159, 95, 28, 139, 123, 98, 125, 196, 15, 70, 194, 253, 54, 14,
    109, 226, 71, 17, 161, 93, 186, 87, 244, 138, 20, 52, 123, 251, 26, 36,
    17, 46, 52, 231, 232, 76, 31, 221, 84, 37, 216, 165, 212, 106, 197, 242,
    98, 43, 39, 175, 254, 145, 190, 84, 118, 222, 187, 136, 120, 163, 236, 249,
];

/// The game's two independent random sequences.
///
/// The *misc* sequence is for things which cannot affect the game, such as
/// choosing a sound.  The *play* sequence is for everything which can, such
/// as monster decisions, and its state is stored in savegames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Random {
    m_index: u8,
    p_index: u8,
    // Always odd.  The C++ code let this grow beyond a byte, but only the
    // low 8 bits ever affected the result.
    p_step: u8,
}

impl Random {
    pub const fn new() -> Self {
        Self {
            m_index: 0,
            p_index: 0,
            p_step: 1,
        }
    }

    /// Returns a number from 0 to 255.
    ///
    /// -AJA- Note: this function should be called for all random values
    /// that do not interfere with demo/netgame synchronisation (for example,
    /// selection of a random sound).
    pub fn M_Random(&mut self) -> u8 {
        self.m_index = self.m_index.wrapping_add(1);
        rndtable[usize::from(self.m_index)]
    }

    /// Returns a number from 0 to 255.
    ///
    /// -AJA- Note: that this function should be called for all random values
    /// values that determine demo/netgame synchronisation (for example,
    /// which way a monster should travel).
    pub fn P_Random(&mut self) -> u8 {
        self.p_index = self.p_index.wrapping_add(self.p_step);
        if self.p_index == 0 {
            self.p_step = self.p_step.wrapping_add(47 * 2);
        }
        rndtable[usize::from(self.p_index)]
    }

    /// Returns a number between -255 and 255, but skewed so that values near
    /// zero have a higher probability.  Replaces "P_Random()-P_Random()" in
    /// the code, which as Lee Killough points out can produce different
    /// results depending upon the order of evaluation.
    ///
    /// -AJA- Note: same usage rules as P_Random.
    pub fn P_RandomNegPos(&mut self) -> i32 {
        let first = i32::from(self.P_Random());
        let second = i32::from(self.P_Random());
        first - second
    }

    /// True with the given chance (0.0 to 1.0), using the misc sequence.
    pub fn M_RandomTest(&mut self, chance: f32) -> bool {
        Self::test(chance, || self.M_Random())
    }

    /// True with the given chance (0.0 to 1.0), using the play sequence.
    pub fn P_RandomTest(&mut self, chance: f32) -> bool {
        Self::test(chance, || self.P_Random())
    }

    // A certain outcome must not consume a value: that would shift every
    // later result.
    fn test(chance: f32, roll: impl FnOnce() -> u8) -> bool {
        if chance <= 0.0 {
            false
        } else if chance >= 1.0 {
            true
        } else {
            f32::from(roll()) / 255.0 < chance
        }
    }

    /// These two routines are used for savegames.
    ///
    /// State of the play sequence, in the form stored in savegames.
    pub fn P_ReadRandomState(&self) -> i32 {
        i32::from(self.p_index) | (i32::from(self.p_step) << 8)
    }

    /// State of the misc sequence, for recording demos.
    pub fn misc_state(&self) -> u8 {
        self.m_index
    }

    /// Restores a state returned by [`Random::misc_state`].
    pub fn set_misc_state(&mut self, state: u8) {
        self.m_index = state;
    }

    /// Restores a state returned by [`Random::P_ReadRandomState`].
    pub fn P_WriteRandomState(&mut self, state: i32) {
        self.p_index = (state & 0xff) as u8;
        self.p_step = 1 + ((state >> 8) & 0xfe) as u8;
    }
}

impl Default for Random {
    fn default() -> Self {
        Self::new()
    }
}

// ---- Interface for the C++ code (declared in cpp/src/m_random.h) ----

static GAME: Mutex<Random> = Mutex::new(Random::new());

fn game() -> MutexGuard<'static, Random> {
    GAME.lock().unwrap_or_else(PoisonError::into_inner)
}

/// State of the game's misc sequence, for recording demos.
pub(crate) fn misc_state() -> u8 {
    game().misc_state()
}

/// Sets the state of the game's misc sequence, for playing demos.
pub(crate) fn set_misc_state(state: u8) {
    game().set_misc_state(state);
}

#[unsafe(no_mangle)]
pub extern "C" fn M_Random() -> c_int {
    game().M_Random().into()
}

#[unsafe(no_mangle)]
pub extern "C" fn P_Random() -> c_int {
    game().P_Random().into()
}

#[unsafe(no_mangle)]
pub extern "C" fn P_RandomNegPos() -> c_int {
    game().P_RandomNegPos()
}

#[unsafe(no_mangle)]
pub extern "C" fn M_RandomTest(chance: f32) -> bool {
    game().M_RandomTest(chance)
}

#[unsafe(no_mangle)]
pub extern "C" fn P_RandomTest(chance: f32) -> bool {
    game().P_RandomTest(chance)
}

#[unsafe(no_mangle)]
pub extern "C" fn P_ReadRandomState() -> c_int {
    game().P_ReadRandomState()
}

#[unsafe(no_mangle)]
pub extern "C" fn P_WriteRandomState(value: c_int) {
    game().P_WriteRandomState(value);
}
