use std::path::Path;

use crate::domain::{
    ArchiveKind, LumpData, LumpError, LumpId, LumpInfo, LumpList, LumpName, TextureLumps,
};

pub trait LumpService {
    /// All lumps of all archives.  The position is the [`LumpId`].
    fn lumps(&self) -> &[LumpInfo];

    /// Finds the lump which is used for a name (`W_CheckNumForName`): the one
    /// in the archive loaded last.  For lumps in the same archive, see
    /// [`LumpKind`](crate::domain::LumpKind).  If they have the same kind too,
    /// it is the last one.
    ///
    /// -ACB- 1999/09/18 Added name to error message
    fn find(&self, name: LumpName) -> Option<LumpId>;

    /// this looks for a graphic lump, skipping anything which would
    /// not be suitable (especially flats and HIRES replacements)
    /// (`W_CheckNumForName_GFX`).
    ///
    /// The last suitable lump is found, whatever its kind.
    fn find_graphic(&self, name: LumpName) -> Option<LumpId>;

    /// Finds a patch which is part of a wall texture
    /// (`W_CheckNumForTexPatch`).
    ///
    /// -AJA- 2004/06/24: Patches should be within the P_START/P_END markers,
    ///       so we should look there first.  Also we should never return a
    ///       flat as a tex-patch.
    fn find_patch(&self, name: LumpName) -> Option<LumpId>;

    /// The number of archives, including those with GL nodes.  Each of those
    /// comes straight after its WAD.
    fn archive_count(&self) -> usize;

    /// The file which contains an archive.
    ///
    /// # Panics
    /// If there is no such archive.
    fn archive_path(&self, archive: usize) -> &Path;

    /// # Panics
    /// If there is no such archive.
    fn archive_kind(&self, archive: usize) -> ArchiveKind;

    /// The lumps in a list of one archive (`W_GetListLumps`).
    ///
    /// Sprites are in sorted order (of name), the others in the order of the
    /// file.  When sprites have the same name, the last one in the file comes
    /// first, because the sprite code uses the first one it finds.
    ///
    /// # Panics
    /// If there is no such archive.
    fn list(&self, archive: usize, list: LumpList) -> &[LumpId];

    /// The lumps which mark the start of a level in one archive (MAP03, E1M7,
    /// etc), in the order of the file.  This includes the markers of GL nodes,
    /// whose names start with `GL_`.
    ///
    /// # Panics
    /// If there is no such archive.
    fn level_markers(&self, archive: usize) -> &[LumpId];

    /// Finds an animated flat: all flats from `start` to `end`, in the order of
    /// the file (`W_FindFlatSequence`).
    ///
    /// Search is from newest wad file to oldest wad file.  Both flats must be
    /// in the same one.
    fn find_flat_sequence(&self, start: LumpName, end: LumpName) -> Option<&[LumpId]>;

    /// The palette and texture definitions of one archive
    /// (`W_GetTextureLumps`).  Without `TEXTURE1` and `TEXTURE2`, the others
    /// are only those of the archive itself.
    ///
    /// # Panics
    /// If there is no such archive.
    fn texture_lumps(&self, archive: usize) -> TextureLumps;

    /// Returns the palette lump that should be used for the given lump
    /// (presumably an image), otherwise `None` (indicating that the global
    /// palette should be used) (`W_GetPaletteForLump`).
    ///
    /// NOTE: when the same WAD as the lump does not contain a palette,
    /// there are two possibilities: search backwards for the "closest"
    /// palette, or simply return -1.  Neither one is ideal, though I tend
    /// to think that searching backwards is more intuitive.
    ///
    /// # Panics
    /// If there is no such lump.
    fn palette_for(&self, id: LumpId) -> Option<LumpId>;

    /// Loads the lump (`W_ReadLump`).
    fn read(&self, id: LumpId) -> Result<LumpData, LumpError>;
}
