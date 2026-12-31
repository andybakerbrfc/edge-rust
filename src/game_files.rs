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
    /// EDGEDS.WAD
    DWad = 3,
    /// A converted DeHackEd patch.
    HWad = 5,
    /// A single lump.
    Lump = 6,
    Ddf = 7,
    Rts = 9,
    DeHackEd = 10,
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

/// The standard DDF and RTS files and the status bar script for Doom.
const DEFINITIONS_WAD: &str = "edgeds.wad";

#[derive(Debug, PartialEq, Eq)]
pub struct MainWads {
    pub iwad: Vec<u8>,
    pub edge_wad: Vec<u8>,
    /// Not required: other files can supply the definitions.
    pub definitions_wad: Option<Vec<u8>>,
}

/// Finds the IWAD, EDGE.WAD and EDGEDS.WAD.  `doom_wad_dir` is the DOOMWADDIR environment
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

    let find = |name: &str| {
        [iwad_dir, game_dir]
            .iter()
            .map(|dir| path::join(dir, name.as_bytes()))
            .find(|file| is_readable(file))
    };
    let edge_wad = find(EDGE_WAD)
        .ok_or_else(|| format!("IdentifyVersion: Could not find required {EDGE_WAD}!\n"))?;

    Ok(MainWads {
        iwad,
        edge_wad,
        definitions_wad: find(DEFINITIONS_WAD),
    })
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
