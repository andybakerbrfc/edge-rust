use std::path::Path;

use crate::domain::LumpError;
use crate::port::InboundArchivePort;

/// Where the GL nodes of levels come from.
pub trait InboundGlNodesPort {
    /// Opens the "GWA" file for a WAD (part of the "GL-Friendly Nodes" specs).
    /// This can take long, because the nodes may have to be built first.
    fn open(&self, wad: &Path) -> Result<Box<dyn InboundArchivePort>, LumpError>;
}
