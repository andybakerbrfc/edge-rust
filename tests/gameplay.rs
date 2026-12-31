//! Proves that gameplay is still the same as in the original C++ version.
//!
//! Each file in tests/gameplay/ has a checksum of the game state for every
//! tic of a one minute game with three bots.  They were recorded with the
//! original EDGE 1.35 source, plus cpp/src/e_statehash.cc and a fixed seed.
//!
//! These tests need the Doom WADs and OpenGL, but do not open a window:
//!
//!     EDGE_TEST_DOOM=/path/to/DOOM.WAD EDGE_TEST_DOOM2=/path/to/DOOM2.WAD \
//!         cargo test --release --test gameplay -- --ignored

use std::path::Path;
use std::process::Command;

fn check(wad_variable: &str, map: &str) {
    let wad = std::env::var(wad_variable)
        .unwrap_or_else(|_| panic!("set {wad_variable} to the location of the WAD"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let expected = std::fs::read_to_string(root.join(format!("tests/gameplay/{map}.txt"))).unwrap();
    let expected: Vec<&str> = expected.lines().collect();

    // a new home directory, so that the user's settings have no effect
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("gameplay-{map}"));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    let recording = home.join("state.txt");

    let output = Command::new(env!("CARGO_BIN_EXE_edge"))
        .current_dir(root)
        .env("SDL_VIDEODRIVER", "offscreen")
        .env("SDL_AUDIODRIVER", "dummy")
        .arg("-home")
        .arg(&home)
        .args(["-windowed", "-width", "320", "-height", "200"])
        .args(["-nosound", "-nomusic", "-iwad", &wad])
        .args(["-warp", map, "-skill", "4", "-bots", "3", "-seed", "12345"])
        .arg("-record-state")
        .arg(&recording)
        .args(["-record-tics", &expected.len().to_string()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "the game failed:\n{}",
        String::from_utf8_lossy(&output.stdout)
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
