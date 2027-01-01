//! Proves that gameplay is still the same as in the original C++ version.
//!
//! Each file in tests/gameplay/ has a checksum of the game state for every
//! tic of a one minute game with three bots.  They were recorded with the
//! original EDGE 1.35 source, plus cpp/src/e_statehash.cc and a fixed seed.
//! When the checksum gets new contents, they have to be made again in the same
//! way: with the first commit of this repository, not with the current code.
//!
//! These tests need the Doom WADs and OpenGL, but do not open a window:
//!
//!     EDGE_TEST_DOOM=/path/to/DOOM.WAD EDGE_TEST_DOOM2=/path/to/DOOM2.WAD \
//!         cargo test --release --test gameplay -- --ignored

mod common;

use std::path::Path;

fn check(wad_variable: &str, map: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let expected = std::fs::read_to_string(root.join(format!("tests/gameplay/{map}.txt"))).unwrap();
    let expected: Vec<&str> = expected.lines().collect();

    let home = common::new_home(&format!("gameplay-{map}"));
    let recording = home.join("state.txt");
    common::run(
        common::game_with_bots(wad_variable, map, &home)
            .arg("-record-state")
            .arg(&recording)
            .args(["-record-tics", &expected.len().to_string()]),
    );

    let actual = std::fs::read_to_string(&recording).unwrap();
    let actual: Vec<&str> = actual.lines().collect();
    if let Some(tic) = (0..expected.len()).find(|&i| actual.get(i) != Some(&expected[i])) {
        panic!("{map}: the game differs from the original from tic {tic}");
    }
}

#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom_e1m1() {
    check("EDGE_TEST_DOOM", "E1M1");
}

#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom_e1m8() {
    check("EDGE_TEST_DOOM", "E1M8");
}

#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom2_map01() {
    check("EDGE_TEST_DOOM2", "MAP01");
}

#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom2_map07() {
    check("EDGE_TEST_DOOM2", "MAP07");
}
