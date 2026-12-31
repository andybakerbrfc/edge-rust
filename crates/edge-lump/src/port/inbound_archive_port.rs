use std::path::Path;

use crate::domain::{ArchiveEntry, LumpError};

/// One open archive.
pub trait InboundArchivePort {
    /// The file which contains the archive.
    fn path(&self) -> &Path;

    /// The directory, in the order of the file.
    fn entries(&self) -> &[ArchiveEntry];

    /// Reads the data of `entries()[index]`.
    fn read(&self, index: usize) -> Result<Vec<u8>, LumpError>;
}
