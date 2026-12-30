//! Pseudo-random numbers from a lookup table (was `m_random.cc`).
//!
//! Based on the DOOM source code, Copyright (C) 1993-1996 id Software, Inc.
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

use std::ffi::c_int;
use std::sync::{Mutex, MutexGuard, PoisonError};

#[rustfmt::skip]
const TABLE: [u8; 256] = [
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
    misc_index: u8,
    play_index: u8,
    // Always odd.  The C++ code let this grow beyond a byte, but only the
    // low 8 bits ever affected the result.
    play_step: u8,
}

impl Random {
    pub const fn new() -> Self {
        Self {
            misc_index: 0,
            play_index: 0,
            play_step: 1,
        }
    }

    /// Next value of the misc sequence.
    pub fn misc(&mut self) -> u8 {
        self.misc_index = self.misc_index.wrapping_add(1);
        TABLE[usize::from(self.misc_index)]
    }

    /// Next value of the play sequence.
    pub fn play(&mut self) -> u8 {
        self.play_index = self.play_index.wrapping_add(self.play_step);
        if self.play_index == 0 {
            self.play_step = self.play_step.wrapping_add(47 * 2);
        }
        TABLE[usize::from(self.play_index)]
    }

    /// A value from -255 to 255, where values near zero are more likely.
    /// Uses two values of the play sequence.
    pub fn play_neg_pos(&mut self) -> i32 {
        let first = i32::from(self.play());
        let second = i32::from(self.play());
        first - second
    }

    /// True with the given chance (0.0 to 1.0), using the misc sequence.
    pub fn misc_test(&mut self, chance: f32) -> bool {
        Self::test(chance, || self.misc())
    }

    /// True with the given chance (0.0 to 1.0), using the play sequence.
    pub fn play_test(&mut self, chance: f32) -> bool {
        Self::test(chance, || self.play())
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

    /// State of the play sequence, in the form stored in savegames.
    pub fn play_state(&self) -> i32 {
        i32::from(self.play_index) | (i32::from(self.play_step) << 8)
    }

    /// Restores a state returned by [`Random::play_state`].
    pub fn set_play_state(&mut self, state: i32) {
        self.play_index = (state & 0xff) as u8;
        self.play_step = 1 + ((state >> 8) & 0xfe) as u8;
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

#[unsafe(no_mangle)]
pub extern "C" fn M_Random() -> c_int {
    game().misc().into()
}

#[unsafe(no_mangle)]
pub extern "C" fn P_Random() -> c_int {
    game().play().into()
}

#[unsafe(no_mangle)]
pub extern "C" fn P_RandomNegPos() -> c_int {
    game().play_neg_pos()
}

#[unsafe(no_mangle)]
pub extern "C" fn M_RandomTest(chance: f32) -> bool {
    game().misc_test(chance)
}

#[unsafe(no_mangle)]
pub extern "C" fn P_RandomTest(chance: f32) -> bool {
    game().play_test(chance)
}

#[unsafe(no_mangle)]
pub extern "C" fn P_ReadRandomState() -> c_int {
    game().play_state()
}

#[unsafe(no_mangle)]
pub extern "C" fn P_WriteRandomState(value: c_int) {
    game().set_play_state(value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequences_are_independent() {
        let mut mixed = Random::new();
        let mut plain = Random::new();
        for _ in 0..1000 {
            mixed.misc();
            assert_eq!(mixed.play(), plain.play());
        }
    }

    #[test]
    fn misc_sequence_repeats_after_256_values() {
        let mut random = Random::new();
        let first: Vec<u8> = (0..256).map(|_| random.misc()).collect();
        let second: Vec<u8> = (0..256).map(|_| random.misc()).collect();
        assert_eq!(first, second);
    }

    #[test]
    fn play_step_changes_when_the_index_wraps() {
        let mut random = Random::new();
        for _ in 0..255 {
            random.play();
        }
        assert_eq!(random.play_step, 1);
        random.play();
        assert_eq!((random.play_index, random.play_step), (0, 95));
    }

    #[test]
    fn certain_outcomes_do_not_consume_a_value() {
        let mut random = Random::new();
        assert!(!random.play_test(0.0));
        assert!(!random.play_test(-1.0));
        assert!(random.play_test(1.0));
        assert!(random.play_test(2.0));
        assert_eq!(random, Random::new());
    }

    #[test]
    fn saved_state_resumes_the_sequence() {
        let mut random = Random::new();
        for _ in 0..12345 {
            random.play();
        }
        let mut restored = Random::new();
        restored.set_play_state(random.play_state());
        for _ in 0..1000 {
            assert_eq!(restored.play(), random.play());
        }
    }
}
