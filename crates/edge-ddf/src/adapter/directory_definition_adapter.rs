use std::path::PathBuf;

use edge_parse::domain::SourceText;
use log::warn;

use crate::domain::{DefError, DefKind};
use crate::port::InboundDefinitionPort;

/// A directory with one file for each kind, such as `things.ddf`: the `-ddf`
/// option.
pub struct DirectoryDefinitionAdapter {
    directory: PathBuf,
}

impl DirectoryDefinitionAdapter {
    pub fn new(directory: PathBuf) -> DirectoryDefinitionAdapter {
        DirectoryDefinitionAdapter { directory }
    }
}

impl InboundDefinitionPort for DirectoryDefinitionAdapter {
    /// -KM- 1998/12/16 This loads the ddf file into memory for parsing.
    /// -AJA- Returns NULL if no such file exists (with a warning).
    ///
    /// Here it is an empty list instead of NULL.
    fn sources(&self, kind: DefKind) -> Result<Vec<SourceText>, DefError> {
        let path = self.directory.join(kind.file_name());
        if !path.exists() {
            // no file ?  No worries, we'll get it from edge.wad...
            warn!("Unable to open: '{}'", path.display());
            return Ok(Vec::new());
        }
        match std::fs::read(&path) {
            Ok(text) => Ok(vec![SourceText { name: kind.file_name().to_owned(), text }]),
            Err(reason) => Err(DefError::Io { path, reason }),
        }
    }
}
