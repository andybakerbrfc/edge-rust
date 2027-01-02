//! Works out where the engine finds and keeps its files (was `InitDirectories`
//! in `e_main.cc`).

#![allow(non_snake_case)]

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::DirBuilderExt;

use crate::args::Args;
use crate::path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Directories {
    /// Settings, savegames and everything else which is written.
    pub home_dir: Vec<u8>,
    /// Game data.
    pub game_dir: Vec<u8>,
    /// External DDF files.
    pub ddf_dir: Vec<u8>,
    pub cache_dir: Vec<u8>,
    pub save_dir: Vec<u8>,
    pub shot_dir: Vec<u8>,
    /// The settings file (not a directory).
    pub cfgfile: Vec<u8>,
}

/// Detects which directories to search for DDFs, WADs and other files in.
/// Creates those which are missing.
///
/// -ES- 2000/01/01 Written.
///
/// `user_home` is the HOME environment variable.  If the game directory
/// contains a file called "parms" then its contents are added to `args`.
pub fn InitDirectories(args: &mut Args, user_home: Option<&[u8]>) -> Result<Directories, String> {
    let option = |args: &Args, name| args.M_GetParm(name).map(|v| v.to_bytes().to_vec());

    let mut home_dir = option(args, "-home").unwrap_or_default();
    // Get the Home Directory from environment if set
    if home_dir.is_empty()
        && let Some(user_home) = user_home
    {
        home_dir = path::PATH_Join(user_home, b".edge");
        if !FS_IsDir(&home_dir) {
            FS_MakeDir(&home_dir);

            // Check whether the directory was created
            if !FS_IsDir(&home_dir) {
                home_dir.clear();
            }
        }
    }
    if home_dir.is_empty() {
        home_dir = b".".to_vec(); // Default to current directory
    }

    // Get the Game Directory from parameter.
    let game_dir = option(args, "-game").unwrap_or_else(|| b".".to_vec());

    // add parameter file "gamedir/parms" if it exists.
    let parms = path::PATH_Join(&game_dir, b"parms");
    if FS_Access(&parms) {
        // Insert it right after the game parameter
        let position = args.M_CheckParm("-game").unwrap_or(0) + 2;
        args.M_ApplyResponseFile(&parms, position)?;
    }

    let ddf_dir =
        option(args, "-ddf").unwrap_or_else(|| path::PATH_Join(&game_dir, b"doom_ddf"));
    let config = option(args, "-config").unwrap_or_else(|| b"edge.cfg".to_vec());

    let result = Directories {
        // config file
        cfgfile: path::PATH_Join(&home_dir, &config),
        // cache directory
        cache_dir: path::PATH_Join(&home_dir, b"cache"),
        // savegame directory
        save_dir: path::PATH_Join(&home_dir, b"savegame"),
        // screenshot directory
        shot_dir: path::PATH_Join(&home_dir, b"screenshot"),
        home_dir,
        game_dir,
        ddf_dir,
    };
    for dir in [&result.cache_dir, &result.save_dir, &result.shot_dir] {
        if !FS_IsDir(dir) {
            FS_MakeDir(dir);
        }
    }
    Ok(result)
}

/// True if `path` is a directory which can be listed.
pub fn FS_IsDir(path: &[u8]) -> bool {
    std::fs::read_dir(OsStr::from_bytes(path)).is_ok()
}

/// True if `path` can be opened for reading.  The C++ function also takes a
/// mode, which was always `ACCESS_READ` in the code moved here.
pub fn FS_Access(path: &[u8]) -> bool {
    std::fs::File::open(OsStr::from_bytes(path)).is_ok()
}

// Failing is not an error here: whatever needs the directory will complain.
fn FS_MakeDir(path: &[u8]) {
    let _ = std::fs::DirBuilder::new()
        .mode(0o775)
        .create(OsStr::from_bytes(path));
}
