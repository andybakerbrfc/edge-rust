//! Reads the definitions in DDF with the crates `edge-ddf` and `edge-boom`.
//!
//! This is the first half of `W_ReadDDF` in the original `w_wad.cc`.  The second half is
//! in `src/w_rts.rs`.

#![allow(non_snake_case)]

use std::collections::HashMap;

use edge_boom::service::{AppendingBoomService, BoomService};
use edge_core::domain::{Colourmap, ColourmapSpecial, Definitions};
use edge_ddf::adapter::DirectoryDefinitionAdapter;
use edge_ddf::domain::{DefError, DefKind};
use edge_ddf::service::{
    CheckingDefCompletionService, DefCompletionService, DefService, TokenisingDefService,
};
use edge_lump::domain::LumpData;
use edge_parse::domain::{ParserOptions, SourceText, Strictness, same_name};
use log::{debug, info, warn};

use crate::path::PATH_GetBasename;

/// A file of the game which can have definitions.
#[derive(Default)]
pub struct DefinitionFile {
    /// For messages.
    pub path: String,
    /// EDGE.WAD had the definitions before EDGEDS.WAD existed
    pub is_standard: bool,
    /// The lumps with DDF, and `ANIMATED` and `SWITCHES`, by their names.
    pub lumps: HashMap<String, LumpData>,
    /// The names and sizes of the lumps between C_START and C_END.
    pub colourmaps: Vec<(String, u32)>,
}

/// What `W_ReadDDF` needs to know about the game.
pub struct DefinitionSources {
    /// In the order in which they are used.
    pub files: Vec<DefinitionFile>,
    /// The option `-ddf`: its definitions replace the standard ones.
    pub external: Option<std::path::PathBuf>,
    /// The name and the contents of the lump with other texts for TNT or Plutonia.
    pub extra_language: Option<(String, LumpData)>,
}

/// Loads the definitions of all kinds, and completes them (`W_ReadDDF` and
/// `DDF_CleanUp`).  Calls `progress` after each kind.
pub fn W_ReadDDF(
    sources: &DefinitionSources,
    strictness: Strictness,
    is_lax: bool,
    progress: impl Fn(usize),
) -> Result<Definitions, DefError> {
    // -AJA- the order here may look strange.  Since DDF files
    // have dependencies between them, it makes more sense to
    // load all lumps of a certain type together (e.g. all
    // DDFSFX lumps before all the DDFTHING lumps).

    // The standard definitions live in EDGEDS.WAD.  The -ddf option
    // replaces them with external files from the given directory.
    if sources.external.is_none() && !have_definitions(&sources.files) {
        return Err(DefError::Missing(
            "No DDF files found.  EDGEDS.WAD must be in the same directory as EDGE.WAD, unless -ddf is used.",
        ));
    }

    let options = ParserOptions {
        engine_version: EDGEVER,
        strictness,
    };
    let external = sources.external.clone();
    let adapter = DirectoryDefinitionAdapter::new(external.unwrap_or_default());
    let service = TokenisingDefService::new(Box::new(adapter), options);
    let mut definitions = Definitions::default();

    for (number, kind) in DefKind::ALL.into_iter().enumerate() {
        if sources.external.is_some() {
            info!("Loading external {}", print_name(kind));
            for file in service.load(kind)? {
                service.apply(&file, &mut definitions)?;
            }
        }
        for file in &sources.files {
            read_file(file, kind, sources, &service, &mut definitions)?;
        }
        progress(number);
    }
    CheckingDefCompletionService::new(is_lax).complete(&mut definitions)?;
    Ok(definitions)
}

/// `HaveDefinitions`.  The original also accepted a file which only has RTS scripts, and
/// then reported that the languages are missing.
fn have_definitions(files: &[DefinitionFile]) -> bool {
    let has_lump = |kind: &DefKind| files.iter().any(|f| f.lumps.contains_key(kind.lump_name()));
    DefKind::ALL.iter().any(has_lump)
}

/// Must be the same number as in `cpp/src/version.h`.
pub const EDGEVER: u32 = 135;

fn print_name(kind: DefKind) -> &'static str {
    match kind {
        DefKind::Languages => "Languages",
        DefKind::Sounds => "Sounds",
        DefKind::Colourmaps => "ColourMaps",
        DefKind::Images => "Images",
        DefKind::Fonts => "Fonts",
        DefKind::Styles => "Styles",
        DefKind::Attacks => "Attacks",
        DefKind::Weapons => "Weapons",
        DefKind::Things => "Things",
        DefKind::Playlists => "Playlists",
        DefKind::Lines => "Lines",
        DefKind::Sectors => "Sectors",
        DefKind::Switches => "Switches",
        DefKind::Animations => "Anims",
        DefKind::Games => "Games",
        DefKind::Levels => "Levels",
    }
}

/// Loads the definitions of one kind from one file.
fn read_file(
    file: &DefinitionFile,
    kind: DefKind,
    sources: &DefinitionSources,
    service: &dyn DefService,
    definitions: &mut Definitions,
) -> Result<(), DefError> {
    let name = kind.lump_name();
    let lump = file.lumps.get(name);
    let is_replaced = file.is_standard && sources.external.is_some();
    if let Some(text) = lump.filter(|_| !is_replaced) {
        info!("Loading {name} from: {}", file.path);
        read_lump(name, text, kind, service, definitions)?;
    }

    // special handling for TNT and Plutonia
    if kind == DefKind::Languages
        && file.is_standard
        && lump.is_some()
        && let Some((name, text)) = &sources.extra_language
    {
        info!("Loading Languages from {name}");
        // the original also gives the name of the usual lump in messages
        read_lump(kind.lump_name(), text, kind, service, definitions)?;
    }

    // handle Boom's ANIMATED and SWITCHES lumps
    if kind == DefKind::Animations
        && let Some(lump) = file.lumps.get("ANIMATED")
    {
        info!("Loading ANIMATED from: {}", file.path);
        AppendingBoomService.add_animations(lump, &mut definitions.animations);
    }
    if kind == DefKind::Switches
        && let Some(lump) = file.lumps.get("SWITCHES")
    {
        info!("Loading SWITCHES from: {}", file.path);
        AppendingBoomService.add_switches(lump, &mut definitions.switches);
    }

    // handle BOOM Colourmaps (between C_START and C_END)
    if kind == DefKind::Colourmaps {
        for (name, size) in &file.colourmaps {
            DDF_ColourmapAddRaw(name, *size, &mut definitions.colourmaps);
        }
    }
    Ok(())
}

fn read_lump(
    name: &str,
    text: &[u8],
    kind: DefKind,
    service: &dyn DefService,
    definitions: &mut Definitions,
) -> Result<(), DefError> {
    let source = SourceText {
        name: name.to_owned(),
        text: text.to_vec(),
    };
    service.apply(&service.parse(kind, &source)?, definitions)
}

/// The lump with other texts for TNT and Plutonia (`LoadTntPlutStrings`).
///
/// MUNDO HACK, but if only fixable by a new wad structure...
pub fn extra_language_lump(iwad: &[u8]) -> Option<&'static str> {
    let base = SourceText::decode(PATH_GetBasename(iwad));
    if same_name(&base, "TNT") {
        Some("TNTLANG")
    } else if same_name(&base, "PLUTONIA") {
        Some("PLUTLANG")
    } else {
        None
    }
}

/// Adds a colourmap of Boom, which is a lump without a definition.
fn DDF_ColourmapAddRaw(lump_name: &str, size: u32, colourmaps: &mut Vec<Colourmap>) {
    if size < 256 {
        warn!("WAD Colourmap '{lump_name}' too small ({size} < 256)");
        return;
    }
    let def = Colourmap {
        lump_name: lump_name.to_owned(),
        start: 0,
        length: (size / 256).min(32) as i32,
        // only names in DDF which start with TEXT have another default
        special: ColourmapSpecial::NONE,
        ..Colourmap::new(lump_name.to_owned())
    };
    debug!(
        "- Added RAW colourmap '{lump_name}' start={} length={}",
        def.start, def.length
    );

    match colourmaps
        .iter_mut()
        .find(|old| same_name(&old.name, lump_name))
    {
        Some(old) => *old = def,
        // not found, create a new one
        None => colourmaps.push(def),
    }
}
