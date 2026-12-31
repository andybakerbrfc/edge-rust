//! Works out which WADs and other data files to load.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use crate::args::Args;
use crate::c_text::show;
use crate::directories::{FS_Access, FS_IsDir};
use crate::path;

/// Same values as `filekind_e` in cpp/src/w_wad.h.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum filekind_e {
    FLKIND_IWad = 0,
    FLKIND_PWad = 1,
    /// EDGE.WAD
    FLKIND_EWad = 2,
    /// EDGEDS.WAD
    FLKIND_DWad = 3,
    /// A converted DeHackEd patch.
    FLKIND_HWad = 5,
    /// A single lump.
    FLKIND_Lump = 6,
    FLKIND_DDF = 7,
    FLKIND_RTS = 9,
    FLKIND_Deh = 10,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct raw_filename_c {
    pub filename: Vec<u8>,
    pub kind: filekind_e,
}

/// The main WADs to look for when no `-iwad` option is given, best first.
static wadname: [&str; 7] = [
    "doom2", "doom", "plutonia", "tnt", "hacx", "freedoom", "freedm",
];

const REQUIREDWAD: &str = "edge";
const EDGEWADEXT: &str = "wad";

/// The standard DDF and RTS files and the status bar script for Doom.
const DEFINITIONS_WAD: &str = "edgeds.wad";

#[derive(Debug, PartialEq, Eq)]
pub struct MainWads {
    pub iwad: Vec<u8>,
    pub edge_wad: Vec<u8>,
    /// Not required: other files can supply the definitions.
    pub definitions_wad: Option<Vec<u8>>,
}

/// Finds the IWAD, EDGE.WAD and EDGEDS.WAD (part of `IdentifyVersion`).
/// `doom_wad_dir` is the DOOMWADDIR environment variable.
pub fn find_main_wads(
    args: &Args,
    game_dir: &[u8],
    doom_wad_dir: Option<&[u8]>,
) -> Result<MainWads, String> {
    // the -iwad option can be a file or a directory
    let option = args.M_GetParm("-iwad").map_or(&b""[..], |v| v.to_bytes());
    let (iwad_dir, iwad_name) = if !option.is_empty() && FS_IsDir(option) {
        (Some(option), &b""[..])
    } else {
        (None, option)
    };
    let iwad_dir = iwad_dir
        .filter(|dir| !dir.is_empty())
        .or(doom_wad_dir.filter(|dir| !dir.is_empty() && FS_IsDir(dir)))
        .unwrap_or(b".");

    let iwad = if iwad_name.is_empty() {
        let mut places = vec![iwad_dir];
        if !iwad_dir.eq_ignore_ascii_case(game_dir) {
            places.push(game_dir);
        }
        places
            .iter()
            .flat_map(|dir| {
                wadname
                    .iter()
                    .map(|name| path::PATH_Join(dir, format!("{name}.wad").as_bytes()))
            })
            .find(|file| FS_Access(file))
            .ok_or("IdentifyVersion: No IWADS found!\n")?
    } else {
        let mut name = iwad_name.to_vec();
        if path::PATH_GetExtension(&name).is_empty() {
            name.extend_from_slice(b".wad");
        }
        let file = if path::PATH_GetDir(&name).is_empty() {
            path::PATH_Join(iwad_dir, &name)
        } else {
            name.clone()
        };
        if !FS_Access(&file) {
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
            .map(|dir| path::PATH_Join(dir, name.as_bytes()))
            .find(|file| FS_Access(file))
    };
    let edge_wad = find(&format!("{REQUIREDWAD}.{EDGEWADEXT}"))
        .ok_or_else(|| {
            format!("IdentifyVersion: Could not find required {REQUIREDWAD}.{EDGEWADEXT}!\n")
        })?;

    Ok(MainWads {
        iwad,
        edge_wad,
        definitions_wad: find(DEFINITIONS_WAD),
    })
}

/// The files given on the command line, in loading order.
pub fn AddCommandLineFiles(args: &Args, game_dir: &[u8]) -> Result<Vec<raw_filename_c>, String> {
    let mut files = Vec::new();

    // "loose" files come before the first option
    let loose = args.values_from(1);
    for name in loose.chain(option_values(args, "-file")) {
        files.push(AddSingleCmdLineFile(name, game_dir)?);
    }

    for (option, kind, wrong) in [
        (
            "-script",
            filekind_e::FLKIND_RTS,
            ["wad", "gwa", "hwa", "ddf", "deh", "bex"].as_slice(),
        ),
        (
            "-deh",
            filekind_e::FLKIND_Deh,
            ["wad", "gwa", "hwa", "ddf", "rts"].as_slice(),
        ),
    ] {
        for name in option_values(args, option) {
            if has_extension(name, wrong) {
                return Err(format!("Illegal filename for {option}: {}\n", show(name)));
            }
            files.push(raw_filename_c {
                kind,
                filename: path::PATH_Join(game_dir, name),
            });
        }
    }
    Ok(files)
}

/// All values of an option which can be used several times.
fn option_values(args: &Args, option: &str) -> Vec<&'static [u8]> {
    let mut values = Vec::new();
    let mut prev = 0;
    while let Some(position) = args.M_CheckNextParm(option, prev) {
        values.extend(args.values_from(position + 1));
        prev = position;
    }
    values
}

fn has_extension(name: &[u8], extensions: &[&str]) -> bool {
    let extension = path::PATH_GetExtension(name);
    extensions
        .iter()
        .any(|e| extension.eq_ignore_ascii_case(e.as_bytes()))
}

fn AddSingleCmdLineFile(name: &[u8], game_dir: &[u8]) -> Result<raw_filename_c, String> {
    if has_extension(name, &["edm"]) {
        return Err("Demos are no longer supported\n".to_owned());
    }
    let kind = if has_extension(name, &["wad"]) {
        filekind_e::FLKIND_PWad
    } else if has_extension(name, &["hwa"]) {
        filekind_e::FLKIND_HWad
    } else if has_extension(name, &["rts"]) {
        filekind_e::FLKIND_RTS
    } else if has_extension(name, &["ddf", "ldf"]) {
        filekind_e::FLKIND_DDF
    } else if has_extension(name, &["deh", "bex"]) {
        filekind_e::FLKIND_Deh
    } else {
        filekind_e::FLKIND_Lump
    };
    Ok(raw_filename_c {
        filename: path::PATH_Join(game_dir, name),
        kind,
    })
}
