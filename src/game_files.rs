//! Works out which WADs and other data files to load.

use crate::args::Args;
use crate::c_text::show;
use crate::directories::{is_dir, is_readable};
use crate::path;

/// Same values as `filekind_e` in cpp/src/w_wad.h.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    IWad = 0,
    PWad = 1,
    /// EDGE.WAD
    EWad = 2,
    /// A converted DeHackEd patch.
    HWad = 4,
    /// A single lump.
    Lump = 5,
    Ddf = 6,
    Rts = 8,
    DeHackEd = 9,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameFile {
    pub name: Vec<u8>,
    pub kind: FileKind,
}

/// The main WADs to look for when no `-iwad` option is given, best first.
const IWADS: [&str; 7] = [
    "doom2", "doom", "plutonia", "tnt", "hacx", "freedoom", "freedm",
];

const EDGE_WAD: &str = "edge.wad";

#[derive(Debug, PartialEq, Eq)]
pub struct MainWads {
    pub iwad: Vec<u8>,
    pub edge_wad: Vec<u8>,
}

/// Finds the IWAD and EDGE.WAD.  `doom_wad_dir` is the DOOMWADDIR environment
/// variable.
pub fn find_main_wads(
    args: &Args,
    game_dir: &[u8],
    doom_wad_dir: Option<&[u8]>,
) -> Result<MainWads, String> {
    // the -iwad option can be a file or a directory
    let option = args.value("-iwad").map_or(&b""[..], |v| v.to_bytes());
    let (iwad_dir, iwad_name) = if !option.is_empty() && is_dir(option) {
        (Some(option), &b""[..])
    } else {
        (None, option)
    };
    let iwad_dir = iwad_dir
        .filter(|dir| !dir.is_empty())
        .or(doom_wad_dir.filter(|dir| !dir.is_empty() && is_dir(dir)))
        .unwrap_or(b".");

    let iwad = if iwad_name.is_empty() {
        let mut places = vec![iwad_dir];
        if !iwad_dir.eq_ignore_ascii_case(game_dir) {
            places.push(game_dir);
        }
        places
            .iter()
            .flat_map(|dir| {
                IWADS
                    .iter()
                    .map(|name| path::join(dir, format!("{name}.wad").as_bytes()))
            })
            .find(|file| is_readable(file))
            .ok_or("IdentifyVersion: No IWADS found!\n")?
    } else {
        let mut name = iwad_name.to_vec();
        if path::extension(&name).is_empty() {
            name.extend_from_slice(b".wad");
        }
        let file = if path::dir(&name).is_empty() {
            path::join(iwad_dir, &name)
        } else {
            name.clone()
        };
        if !is_readable(&file) {
            return Err(format!(
                "IdentifyVersion: Unable to add specified '{}'",
                show(&name)
            ));
        }
        file
    };

    let edge_wad = [iwad_dir, game_dir]
        .iter()
        .map(|dir| path::join(dir, EDGE_WAD.as_bytes()))
        .find(|file| is_readable(file))
        .ok_or_else(|| format!("IdentifyVersion: Could not find required {EDGE_WAD}!\n"))?;

    Ok(MainWads { iwad, edge_wad })
}

/// The files given on the command line, in loading order.
pub fn command_line_files(args: &Args, game_dir: &[u8]) -> Result<Vec<GameFile>, String> {
    let mut files = Vec::new();

    // "loose" files come before the first option
    let loose = args.values_from(1);
    for name in loose.chain(option_values(args, "-file")) {
        files.push(GameFile {
            kind: kind_of(name)?,
            name: path::join(game_dir, name),
        });
    }

    for (option, kind, wrong) in [
        (
            "-script",
            FileKind::Rts,
            ["wad", "gwa", "hwa", "ddf", "deh", "bex"].as_slice(),
        ),
        (
            "-deh",
            FileKind::DeHackEd,
            ["wad", "gwa", "hwa", "ddf", "rts"].as_slice(),
        ),
    ] {
        for name in option_values(args, option) {
            if has_extension(name, wrong) {
                return Err(format!("Illegal filename for {option}: {}\n", show(name)));
            }
            files.push(GameFile {
                kind,
                name: path::join(game_dir, name),
            });
        }
    }
    Ok(files)
}

/// All values of an option which can be used several times.
fn option_values(args: &Args, option: &str) -> Vec<&'static [u8]> {
    let mut values = Vec::new();
    let mut prev = 0;
    while let Some(position) = args.find_after(option, prev) {
        values.extend(args.values_from(position + 1));
        prev = position;
    }
    values
}

fn has_extension(name: &[u8], extensions: &[&str]) -> bool {
    let extension = path::extension(name);
    extensions
        .iter()
        .any(|e| extension.eq_ignore_ascii_case(e.as_bytes()))
}

fn kind_of(name: &[u8]) -> Result<FileKind, String> {
    if has_extension(name, &["edm"]) {
        return Err("Demos are no longer supported\n".to_owned());
    }
    Ok(if has_extension(name, &["wad"]) {
        FileKind::PWad
    } else if has_extension(name, &["hwa"]) {
        FileKind::HWad
    } else if has_extension(name, &["rts"]) {
        FileKind::Rts
    } else if has_extension(name, &["ddf", "ldf"]) {
        FileKind::Ddf
    } else if has_extension(name, &["deh", "bex"]) {
        FileKind::DeHackEd
    } else {
        FileKind::Lump
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::tests::args;

    /// A temporary directory holding some empty files.
    struct TempDir(std::path::PathBuf);

    impl TempDir {
        fn new(name: &str, files: &[&str]) -> Self {
            let dir =
                std::env::temp_dir().join(format!("edge-files-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            for file in files {
                std::fs::write(dir.join(file), "").unwrap();
            }
            Self(dir)
        }
        fn name(&self) -> &str {
            self.0.to_str().unwrap()
        }
        fn file(&self, name: &str) -> Vec<u8> {
            format!("{}/{name}", self.name()).into_bytes()
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn files(list: &[&str]) -> Vec<(String, FileKind)> {
        command_line_files(&args(list), b"game")
            .unwrap()
            .iter()
            .map(|f| (show(&f.name), f.kind))
            .collect()
    }

    #[test]
    fn doom2_is_preferred() {
        let dir = TempDir::new("prefer", &["doom.wad", "doom2.wad", "edge.wad"]);
        let wads = find_main_wads(&args(&["-iwad", dir.name()]), b".", None).unwrap();
        assert_eq!(wads.iwad, dir.file("doom2.wad"));
        assert_eq!(wads.edge_wad, dir.file("edge.wad"));
    }

    #[test]
    fn iwad_name_gets_extension_and_directory() {
        let dir = TempDir::new("name", &["tnt.wad", "edge.wad"]);
        let env = Some(dir.name().as_bytes());
        let wads = find_main_wads(&args(&["-iwad", "tnt"]), b".", env).unwrap();
        assert_eq!(wads.iwad, dir.file("tnt.wad"));
    }

    #[test]
    fn game_directory_is_searched_last() {
        let iwads = TempDir::new("iwads", &["tnt.wad"]);
        let game = TempDir::new("game", &["doom2.wad", "edge.wad"]);
        let env = Some(iwads.name().as_bytes());
        let wads = find_main_wads(&args(&[]), game.name().as_bytes(), env).unwrap();
        assert_eq!(wads.iwad, iwads.file("tnt.wad"));
        assert_eq!(wads.edge_wad, game.file("edge.wad"));
    }

    #[test]
    fn missing_wads() {
        let empty = TempDir::new("empty", &[]);
        let dir = empty.name();
        let find = |list: &[&str]| find_main_wads(&args(list), dir.as_bytes(), None).unwrap_err();
        assert!(find(&["-iwad", dir]).contains("No IWADS found"));
        assert!(find(&["-iwad", "nope"]).contains("Unable to add specified 'nope.wad'"));

        let no_edge = TempDir::new("no-edge", &["doom.wad"]);
        let error = find_main_wads(
            &args(&["-iwad", no_edge.name()]),
            no_edge.name().as_bytes(),
            None,
        );
        assert!(error.unwrap_err().contains("required edge.wad"));
    }

    #[test]
    fn kinds_and_loading_order() {
        assert_eq!(
            files(&[
                "loose.WAD", "-deh", "p.bex", "-file", "a.wad", "/abs/b.ddf", "-fast", "-script",
                "s.rts", "-FILE", "c.hwa", "lump",
            ]),
            [
                ("game/loose.WAD".to_owned(), FileKind::PWad),
                ("game/a.wad".to_owned(), FileKind::PWad),
                ("/abs/b.ddf".to_owned(), FileKind::Ddf),
                ("game/c.hwa".to_owned(), FileKind::HWad),
                ("game/lump".to_owned(), FileKind::Lump),
                ("game/s.rts".to_owned(), FileKind::Rts),
                ("game/p.bex".to_owned(), FileKind::DeHackEd),
            ]
        );
    }

    #[test]
    fn unsuitable_files_are_refused() {
        let error = |list: &[&str]| command_line_files(&args(list), b".").unwrap_err();
        assert_eq!(
            error(&["-script", "a.wad"]),
            "Illegal filename for -script: a.wad\n"
        );
        assert_eq!(error(&["-deh", "a.RTS"]), "Illegal filename for -deh: a.RTS\n");
        assert!(error(&["-file", "a.edm"]).contains("no longer supported"));
    }
}
