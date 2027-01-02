use std::io;
use std::path::{Path, PathBuf};

use crate::port::OutboundGwaPort;

/// Replaces the file if it exists.
pub struct GwaFileAdapter {
    path: PathBuf,
}

impl GwaFileAdapter {
    pub fn new(path: &Path) -> GwaFileAdapter {
        GwaFileAdapter { path: path.to_owned() }
    }
}

impl OutboundGwaPort for GwaFileAdapter {
    fn name(&self) -> String {
        self.path.display().to_string()
    }

    fn write(&self, data: &[u8]) -> io::Result<()> {
        std::fs::write(&self.path, data)
    }
}
