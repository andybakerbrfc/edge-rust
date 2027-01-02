//! Unit tests for `src/directories.rs`.

mod common;

use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use common::args;
use edge::directories::InitDirectories;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("edge-dirs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn bytes(path: &Path) -> &[u8] {
    path.as_os_str().as_bytes()
}

#[test]
fn default_home_is_created_in_the_users_home() {
    let temp = temp_dir("default");
    let dirs = InitDirectories(&mut args(&[]), Some(bytes(&temp))).unwrap();
    assert_eq!(dirs.home_dir, bytes(&temp.join(".edge")));
    assert_eq!(dirs.cfgfile, bytes(&temp.join(".edge/edge.cfg")));
    assert_eq!(dirs.game_dir, b".");
    assert_eq!(dirs.ddf_dir, b"./doom_ddf");
    for name in ["cache", "savegame", "screenshot"] {
        assert!(temp.join(".edge").join(name).is_dir(), "{name}");
    }
    std::fs::remove_dir_all(temp).unwrap();
}

#[test]
fn options_override_the_defaults() {
    let temp = temp_dir("options");
    let home = temp.to_str().unwrap();
    let mut args = args(&["-home", home, "-ddf", "my_ddf", "-config", "/etc/my.cfg"]);
    let dirs = InitDirectories(&mut args, Some(b"/nowhere")).unwrap();
    assert_eq!(dirs.home_dir, home.as_bytes());
    assert_eq!(dirs.ddf_dir, b"my_ddf");
    assert_eq!(dirs.cfgfile, b"/etc/my.cfg");
    std::fs::remove_dir_all(temp).unwrap();
}

#[test]
fn parms_file_is_added_after_the_game_option() {
    let temp = temp_dir("parms");
    std::fs::write(temp.join("parms"), "-ddf from_parms").unwrap();
    let dir = temp.to_str().unwrap();
    let mut args = args(&["-home", dir, "-game", dir, "-fast"]);
    let dirs = InitDirectories(&mut args, None).unwrap();
    assert_eq!(dirs.ddf_dir, b"from_parms");
    assert_eq!(args.M_CheckParm("-ddf"), Some(5));
    assert_eq!(args.M_CheckParm("-fast"), Some(7));
    std::fs::remove_dir_all(temp).unwrap();
}
