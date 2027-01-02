//! Compares the random number code with output recorded from the original
//! C++ version (m_random.cc, built with the flags of the Linux makefile).

use edge::random::Random;

/// 64-bit FNV-1a, as used by the program which recorded the C++ output.
struct Hash(u64);

impl Hash {
    fn new() -> Self {
        Self(14695981039346656037)
    }
    fn add(&mut self, byte: u8) {
        self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(1099511628211);
    }
}

#[test]
fn first_values() {
    let mut random = Random::new();
    let play: Vec<u8> = (0..16).map(|_| random.P_Random()).collect();
    assert_eq!(
        play,
        [8, 109, 220, 222, 241, 149, 107, 75, 248, 254, 140, 16, 66, 74, 21, 211]
    );
    let misc: Vec<u8> = (0..8).map(|_| random.M_Random()).collect();
    assert_eq!(misc, [8, 109, 220, 222, 241, 149, 107, 75]);
}

#[test]
fn neg_pos_values() {
    let mut random = Random::new();
    let values: Vec<i32> = (0..8).map(|_| random.P_RandomNegPos()).collect();
    assert_eq!(values, [-101, -2, 92, 32, -6, 124, -8, -190]);
}

#[test]
fn long_play_sequence() {
    let mut random = Random::new();
    let mut hash = Hash::new();
    for _ in 0..200_000 {
        hash.add(random.P_Random());
    }
    assert_eq!(hash.0, 2132506595435557767);
    assert_eq!(random.P_ReadRandomState(), 51136);
}

#[test]
fn every_savegame_state() {
    let mut random = Random::new();
    let mut hash = Hash::new();
    for state in 0..65536 {
        random.P_WriteRandomState(state);
        for _ in 0..4 {
            hash.add(random.P_Random());
        }
        let [low, high, ..] = random.P_ReadRandomState().to_le_bytes();
        hash.add(low);
        hash.add(high);
    }
    assert_eq!(hash.0, 13499194800733294729);
}

#[test]
fn chance_tests() {
    let mut random = Random::new();
    let mut hash = Hash::new();
    for percent in -1..=101 {
        for _ in 0..300 {
            hash.add(random.P_RandomTest(percent as f32 / 100.0).into());
        }
    }
    assert_eq!(hash.0, 17013793778178752596);
    assert_eq!(random.P_ReadRandomState(), 39268);
}
