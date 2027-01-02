/// The role of an archive in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    /// The main game WAD.  DDF and RTS lumps in it have no special meaning.
    Main,
    /// Any other WAD.
    AddOn,
    /// raw lump (no extension), or a DDF file
    SingleLump,
    /// glbsp node wad.  The service opens these by itself.
    GlNodes,
}

/// directory entry of an archive
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveEntry {
    /// The name as it is in the file.  Case matters for some special lumps.
    pub raw_name: [u8; 8],
    pub size: u32,
}

impl ArchiveEntry {
    /// The name without the zeros after it, in the case used in the file.
    pub fn name_in_file(&self) -> &[u8] {
        let len = self.raw_name.iter().position(|&b| b == 0).unwrap_or(8);
        &self.raw_name[..len]
    }
}
