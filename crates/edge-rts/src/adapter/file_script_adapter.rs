use std::path::{Path, PathBuf};

use edge_parse::domain::SourceText;

use crate::domain::RadScriptError;
use crate::port::InboundScriptPort;

/// `rscript.rts` in the directory of the `-ddf` option, and single files.
pub struct FileScriptAdapter {
    directory: Option<PathBuf>,
    files: Vec<PathBuf>,
}

impl FileScriptAdapter {
    /// `rscript.rts` may be missing, but `files` must exist.
    pub fn new(directory: Option<PathBuf>, files: Vec<PathBuf>) -> FileScriptAdapter {
        FileScriptAdapter { directory, files }
    }

    /// Loads the script file into memory for parsing.
    ///
    /// -AJA- 2000/01/04: written, based on DDF_MainCacheFile
    /// -AJA- FIXME: merge them both into a single utility routine.
    ///       (BETTER: a single utility parsing module).
    ///
    /// In Rust, `std::fs::read` is this routine.
    fn read(path: &Path) -> Result<SourceText, RadScriptError> {
        match std::fs::read(path) {
            Ok(text) => Ok(SourceText { name: path.display().to_string(), text }),
            Err(reason) => Err(RadScriptError::Io { path: path.to_owned(), reason }),
        }
    }
}

impl InboundScriptPort for FileScriptAdapter {
    fn sources(&self) -> Result<Vec<SourceText>, RadScriptError> {
        let standard = self.directory.iter().map(|directory| directory.join("rscript.rts"));
        let standard = standard.filter(|path| path.exists());
        standard.chain(self.files.iter().cloned()).map(|path| Self::read(&path)).collect()
    }
}
