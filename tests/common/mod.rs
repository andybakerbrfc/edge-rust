//! Helpers shared by several test files.

// not every test uses all of them
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use edge::args::Args;

/// Command line arguments, without the program name.
pub fn args(list: &[&str]) -> Args {
    let list: Vec<Vec<u8>> = std::iter::once("edge")
        .chain(list.iter().copied())
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    Args::M_InitArguments(&list, None).unwrap()
}

/// An empty home directory for a game, so that the user's settings have no
/// effect.
pub fn new_home(name: &str) -> PathBuf {
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    home
}

/// Prepares a game without window and sound.  `wad_variable` is the
/// environment variable with the location of the WAD.
pub fn game(wad_variable: &str, home: &Path) -> Command {
    let wad = std::env::var(wad_variable)
        .unwrap_or_else(|_| panic!("set {wad_variable} to the location of the WAD"));
    let mut command = Command::new(env!("CARGO_BIN_EXE_edge"));
    command
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("SDL_VIDEODRIVER", "offscreen")
        .env("SDL_AUDIODRIVER", "dummy")
        .arg("-home")
        .arg(home)
        .args(["-windowed", "-width", "320", "-height", "200"])
        .args(["-nosound", "-nomusic", "-iwad", &wad]);
    command
}

/// Prepares a repeatable game with three bots.
pub fn game_with_bots(wad_variable: &str, map: &str, home: &Path) -> Command {
    let mut command = game(wad_variable, home);
    command.args(["-warp", map, "-skill", "4", "-bots", "3", "-seed", "12345"]);
    command
}

/// Waits for the end of the game, which must not be an error.
pub fn run(command: &mut Command) {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "the game failed:\n{}",
        String::from_utf8_lossy(&output.stdout)
    );
}
