use super::lump_name::LumpName;

/// Number of a lump, counted through all archives in the order of loading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LumpId(pub usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LumpInfo {
    pub name: LumpName,
    /// one of the LMKIND values.  For sorting, this is the least
    /// significant aspect (but still necessary).
    pub kind: LumpKind,
    pub size: u32,
    /// file number: the archives are counted in the order of loading.
    ///
    /// When lumps have the same name, the one with the highest number is
    /// used.  (The C++ code has a separate `sort_index` for this, "with some
    /// tweaks for handling GWA files (especially dynamic ones)".)
    pub archive: usize,
}

/// What a lump is (`lump_kind_e`), judging by its name and the markers around it.
///
/// The order matters: when one archive has two lumps of the same name, the
/// later kind in this list is found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LumpKind {
    /// fallback value
    Normal,
    /// X_START, X_END, S_SKIN, level name
    Marker,
    /// palette, pnames, texture1/2
    TextureData,
    /// DDF, RTS lump.  Also COAL scripts, and BOOM stuff (`ANIMATED` and
    /// `SWITCHES`).
    Definition,
    /// Between `TX_START` and `TX_END`.
    Texture,
    Colourmap,
    Flat,
    Sprite,
    Patch,
    /// Between `HI_START` and `HI_END`.
    HighResolution,
}

/// The lists for sprites, flats, patches (stuff between markers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LumpList {
    Sprites,
    Flats,
    Patches,
    Colourmaps,
    Textures,
    HighResolution,
}

impl LumpList {
    pub(crate) const COUNT: usize = 6;
}

/// The palette and texture definitions of an archive (`wadtex_resource_c`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TextureLumps {
    pub palette: Option<LumpId>,
    pub pnames: Option<LumpId>,
    pub texture1: Option<LumpId>,
    pub texture2: Option<LumpId>,
}
