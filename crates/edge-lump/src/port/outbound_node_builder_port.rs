use std::path::Path;

/// The node builder (glBSP).  It reads and writes files by itself.
pub trait OutboundNodeBuilderPort {
    /// Attempt to build nodes for the WAD file `wad`, and write them to the
    /// file `gwa` (`GB_BuildNodes`).
    fn build(&self, wad: &Path, gwa: &Path) -> Result<(), String>;
}
