//! Proves that the GWA files are the same as those of the C version (glBSP 2.27).
//!
//! The hashes are those of files which the C version wrote, before it was removed.  Only
//! the time in them was replaced by that of these tests.

mod common;

use common::{build, hash, huge_level, random_level};

/// All random levels from `first` on, 100 in total.  Errors count as an empty file.
fn hash_of_100(first: u64) -> u64 {
    let hashes: Vec<u8> = (first..first + 100)
        .flat_map(|seed| hash(&build(random_level(seed).wad()).unwrap_or_default()).to_le_bytes())
        .collect();
    hash(&hashes)
}

#[test]
fn random_levels_are_the_same() {
    let hashes: Vec<u64> = (0..10).map(|i| hash_of_100(i * 100)).collect();
    assert_eq!(hashes, [
        0xAD91_4247_4CA1_1E05,
        0xB41E_8B45_A8B2_9C0A,
        0x328B_A170_60B4_A878,
        0x3912_CCCF_CCAC_B62A,
        0x9A23_8342_5092_3313,
        0xDBE3_0699_F522_251D,
        0x8925_FC0B_6A96_5BFA,
        0x22FD_EDE8_9FDC_A51B,
        0xAC1A_0F03_CDA1_02B7,
        0x82D9_AFB4_30C6_E239,
    ]);
}

#[test]
#[ignore = "takes long"]
fn a_level_in_the_format_v5_is_the_same() {
    let gwa = build(huge_level().wad()).unwrap();
    assert_eq!(hash(&gwa), 0x58DC_5291_9444_0520);
}

/// These tests need the Doom WADs, version 1.9:
///
///     EDGE_TEST_DOOM=/path/to/DOOM.WAD EDGE_TEST_DOOM2=/path/to/DOOM2.WAD \
///         cargo test -p edge-bsp-gen --test matches_cpp -- --ignored
fn check_game(wad_variable: &str, expected: u64) {
    let wad = std::env::var(wad_variable)
        .unwrap_or_else(|_| panic!("set {wad_variable} to the location of the WAD"));
    let gwa = build(std::fs::read(wad).unwrap()).unwrap();
    assert_eq!(hash(&gwa), expected);
}

#[test]
#[ignore = "needs DOOM.WAD"]
fn doom_is_the_same() {
    check_game("EDGE_TEST_DOOM", 0x6839_1BB4_77EA_8F79);
}

#[test]
#[ignore = "needs DOOM2.WAD"]
fn doom2_is_the_same() {
    check_game("EDGE_TEST_DOOM2", 0x0C25_DE67_3793_AEC7);
}
