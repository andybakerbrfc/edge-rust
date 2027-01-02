use std::path::Path;

use crate::domain::{ArchiveEntry, LumpData, LumpError};

/// One open archive.  Any thread may read it, such as the one of the music
/// player.
pub trait InboundArchivePort: Send + Sync {
    /// The file which contains the archive.
    fn path(&self) -> &Path;

    /// The directory, in the order of the file.
    fn entries(&self) -> &[ArchiveEntry];

    /// Reads the data of `entries()[index]`.
    fn read(&self, index: usize) -> Result<LumpData, LumpError>;
}
