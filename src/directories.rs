//! Works out where the engine finds and keeps its files.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::DirBuilderExt;

use crate::args::Args;
use crate::path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Directories {
    /// Settings, savegames and everything else which is written.
    pub home: Vec<u8>,
    /// Game data.
    pub game: Vec<u8>,
    /// External DDF files.
    pub ddf: Vec<u8>,
    pub cache: Vec<u8>,
    pub save: Vec<u8>,
    pub screenshot: Vec<u8>,
    /// The settings file (not a directory).
    pub config: Vec<u8>,
}

impl Directories {
    /// Finds the directories, and creates those which are missing.
    ///
    /// `user_home` is the HOME environment variable.  If the game directory
    /// contains a file called "parms" then its contents are added to `args`.
    pub fn find(args: &mut Args, user_home: Option<&[u8]>) -> Result<Self, String> {
        let option = |args: &Args, name| args.value(name).map(|v| v.to_bytes().to_vec());

        let mut home = option(args, "-home").unwrap_or_default();
        if home.is_empty()
            && let Some(user_home) = user_home
        {
            home = path::join(user_home, b".edge");
            create(&home);
            if !is_dir(&home) {
                home.clear();
            }
        }
        if home.is_empty() {
            home = b".".to_vec();
        }

        let game = option(args, "-game").unwrap_or_else(|| b".".to_vec());

        let parms = path::join(&game, b"parms");
        if is_readable(&parms) {
            // straight after the -game option and its value
            let position = args.find("-game").unwrap_or(0) + 2;
            args.apply_response_file(&parms, position)?;
        }

        let ddf = option(args, "-ddf").unwrap_or_else(|| path::join(&game, b"doom_ddf"));
        let config = option(args, "-config").unwrap_or_else(|| b"edge.cfg".to_vec());

        let result = Self {
            config: path::join(&home, &config),
            cache: path::join(&home, b"cache"),
            save: path::join(&home, b"savegame"),
            screenshot: path::join(&home, b"screenshot"),
            home,
            game,
            ddf,
        };
        create(&result.cache);
        create(&result.save);
        create(&result.screenshot);
        Ok(result)
    }
}

/// True if `path` is a directory which can be listed.
pub fn is_dir(path: &[u8]) -> bool {
    std::fs::read_dir(OsStr::from_bytes(path)).is_ok()
}

/// True if `path` can be opened for reading.
pub fn is_readable(path: &[u8]) -> bool {
    std::fs::File::open(OsStr::from_bytes(path)).is_ok()
}

// Failing is not an error here: whatever needs the directory will complain.
fn create(path: &[u8]) {
    if !is_dir(path) {
        let _ = std::fs::DirBuilder::new()
            .mode(0o775)
            .create(OsStr::from_bytes(path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::tests::args;
    use std::path::{Path, PathBuf};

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
        let dirs = Directories::find(&mut args(&[]), Some(bytes(&temp))).unwrap();
        assert_eq!(dirs.home, bytes(&temp.join(".edge")));
        assert_eq!(dirs.config, bytes(&temp.join(".edge/edge.cfg")));
        assert_eq!(dirs.game, b".");
        assert_eq!(dirs.ddf, b"./doom_ddf");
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
        let dirs = Directories::find(&mut args, Some(b"/nowhere")).unwrap();
        assert_eq!(dirs.home, home.as_bytes());
        assert_eq!(dirs.ddf, b"my_ddf");
        assert_eq!(dirs.config, b"/etc/my.cfg");
        std::fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn parms_file_is_added_after_the_game_option() {
        let temp = temp_dir("parms");
        std::fs::write(temp.join("parms"), "-ddf from_parms").unwrap();
        let dir = temp.to_str().unwrap();
        let mut args = args(&["-home", dir, "-game", dir, "-fast"]);
        let dirs = Directories::find(&mut args, None).unwrap();
        assert_eq!(dirs.ddf, b"from_parms");
        assert_eq!(args.find("-ddf"), Some(5));
        assert_eq!(args.find("-fast"), Some(7));
        std::fs::remove_dir_all(temp).unwrap();
    }
}
