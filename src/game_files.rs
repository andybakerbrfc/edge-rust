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
    /// iwad file
    FLKIND_IWad = 0,
    /// normal .wad file
    FLKIND_PWad = 1,
    /// EDGE.wad
    FLKIND_EWad = 2,
    /// EDGEDS.wad (standard DDF, RTS and status bar)
    FLKIND_DWad = 3,
    /// raw lump (no extension)
    FLKIND_Lump = 5,
    /// .ddf or .ldf file
    FLKIND_DDF = 6,
    /// .rts script
    FLKIND_RTS = 8,
}

/// Raw filenames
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
///
/// Adds an IWAD and EDGE.WAD. -ES-  2000/01/01 Rewritten.
pub fn find_main_wads(
    args: &Args,
    game_dir: &[u8],
    doom_wad_dir: Option<&[u8]>,
) -> Result<MainWads, String> {
    // Check -iwad parameter, find out if it is the IWADs directory
    let option = args.M_GetParm("-iwad").map_or(&b""[..], |v| v.to_bytes());
    let (iwad_dir, iwad_name) = if !option.is_empty() && FS_IsDir(option) {
        (Some(option), &b""[..])
    } else {
        (None, option)
    };
    // If we haven't yet set the IWAD directory, then we check
    // the DOOMWADDIR environment variable
    //
    // Should the IWAD directory not be set by now, then we
    // use our standby option of the current directory.
    let iwad_dir = iwad_dir
        .filter(|dir| !dir.is_empty())
        .or(doom_wad_dir.filter(|dir| !dir.is_empty() && FS_IsDir(dir)))
        .unwrap_or(b".");

    let iwad = if iwad_name.is_empty() {
        // IWAD directory & game directory differ
        // therefore do a second loop which will
        // mean we check both.
        let mut places = vec![iwad_dir];
        if !iwad_dir.eq_ignore_ascii_case(game_dir) {
            places.push(game_dir);
        }
        // go through the available wad names constructing an access
        // name for each, adding the file if they exist.
        //
        // -ACB- 2000/06/08 Quit after we found a file - don't load
        //                  more than one IWAD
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
        // Should the IWAD Parameter not be empty then it means
        // that one was given which is not a directory. Therefore
        // we assume it to be a name
        let mut name = iwad_name.to_vec();

        // Is it missing the extension?
        if path::PATH_GetExtension(&name).is_empty() {
            name.extend_from_slice(b".wad");
        }

        // If no directory given use the IWAD directory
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

    // Emulate this behaviour?

    // Look for the required wad in the IWADs dir and then the gamedir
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

    // first handle "loose" files (arguments before the first option)
    let loose = args.values_from(1);
    // next handle the -file option (we allow multiple uses)
    for name in loose.chain(option_values(args, "-file")) {
        files.push(AddSingleCmdLineFile(name, game_dir)?);
    }

    // scripts....
    for name in option_values(args, "-script") {
        // sanity check...
        if has_extension(name, &["wad", "gwa", "ddf"]) {
            return Err(format!("Illegal filename for -script: {}\n", show(name)));
        }
        files.push(raw_filename_c {
            kind: filekind_e::FLKIND_RTS,
            filename: path::PATH_Join(game_dir, name),
        });
    }
    Ok(files)
}

/// All values of an option which can be used several times.
fn option_values(args: &Args, option: &str) -> Vec<&'static [u8]> {
    let mut values = Vec::new();
    let mut prev = 0;
    while let Some(position) = args.M_CheckNextParm(option, prev) {
        // the parms after p are wadfile/lump names,
        // go until end of parms or another '-' preceded parm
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
    // no need to check for GWA (shouldn't be added manually)
    let kind = if has_extension(name, &["wad"]) {
        filekind_e::FLKIND_PWad
    } else if has_extension(name, &["rts"]) {
        filekind_e::FLKIND_RTS
    } else if has_extension(name, &["ddf", "ldf"]) {
        filekind_e::FLKIND_DDF
    } else {
        filekind_e::FLKIND_Lump
    };
    Ok(raw_filename_c {
        filename: path::PATH_Join(game_dir, name),
        kind,
    })
}
