//! Reads the scripts in RTS with the crate `edge-rts`.
//!
//! This is the second half of `W_ReadDDF` in the original `w_wad.cc`.

#![allow(non_snake_case)]

use std::path::PathBuf;

use edge_core::domain::{Definitions, RadScriptMap};
use edge_lump::domain::LumpData;
use edge_parse::domain::{ParserOptions, SourceText, Strictness};
use edge_rts::adapter::FileScriptAdapter;
use edge_rts::domain::RadScriptError;
use edge_rts::port::InboundScriptPort;
use edge_rts::service::{LineByLineRadScriptService, RadScriptService};
use log::{debug, info};

use crate::w_ddf::EDGEVER;

/// A file of the game with scripts.
pub enum ScriptFile {
    Rts(PathBuf),
    /// The lump `RSCRIPT` of a WAD file.
    Lump {
        /// The path of the WAD file, for messages.
        path: String,
        /// EDGE.WAD had the definitions before EDGEDS.WAD existed
        is_standard: bool,
        text: LumpData,
    },
}

/// What `W_ReadRTS` needs to know about the game.
pub struct ScriptSources {
    /// In the order in which they are used.
    pub files: Vec<ScriptFile>,
    /// The option `-ddf`: its script replaces the standard one.
    pub external: Option<PathBuf>,
}

/// Loads all scripts.
///
/// -AJA- 2000/04/21.
pub fn W_ReadRTS(
    sources: ScriptSources,
    definitions: &Definitions,
    strictness: Strictness,
) -> Result<Vec<RadScriptMap>, RadScriptError> {
    let options = ParserOptions {
        engine_version: EDGEVER,
        strictness,
    };
    LineByLineRadScriptService::new(Box::new(sources), options).load(definitions)
}

impl InboundScriptPort for ScriptSources {
    fn sources(&self) -> Result<Vec<SourceText>, RadScriptError> {
        let mut texts = Vec::new();

        // The standard scripts live in EDGEDS.WAD.  The -ddf option
        // replaces them with an external file from the given directory.
        if self.external.is_some() {
            info!("Loading external RadTrig");
            texts.extend(FileScriptAdapter::new(self.external.clone(), Vec::new()).sources()?);
        }

        for file in &self.files {
            match file {
                // all script files get parsed here
                ScriptFile::Rts(path) => {
                    info!("Loading RTS script: {}", path.display());
                    texts.extend(FileScriptAdapter::new(None, vec![path.clone()]).sources()?);
                }
                ScriptFile::Lump { is_standard, .. } if *is_standard && self.external.is_some() => {
                }
                ScriptFile::Lump { path, text, .. } => {
                    info!("Loading RSCRIPT from: {path}");
                    debug!("RTS: Loading LUMP (size={})", text.len());
                    texts.push(SourceText {
                        name: "RSCRIPT LUMP".to_owned(),
                        text: text.to_vec(),
                    });
                }
            }
        }
        Ok(texts)
    }
}
