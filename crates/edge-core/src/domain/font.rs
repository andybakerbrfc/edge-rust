/// A font (`fontdef_c`).
///
/// -AJA- 2004/11/13 Fonts.ddf
#[derive(Clone, Debug, PartialEq)]
pub struct Font {
    pub name: String,
    pub kind: FontKind,
    /// The last one in the file is the first one here, as in C++.
    pub patches: Vec<FontPatch>,
    /// Empty if there is none.
    pub missing_patch: String,
    pub image_name: String,
}

/// `fonttype_e`.  C++ also had `FNTYP_UNSET`, which no font could keep.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FontKind {
    /// font is made up of individual patches
    Patch,
    /// font consists of one big image (16x16 chars)
    Image,
}

/// The patches for a range of characters (`fontpatch_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct FontPatch {
    /// The characters are signed, as in C++: those from 128 on are negative,
    /// unless they are written as a number.
    pub first: i32,
    pub last: i32,
    /// The patch of the first character.
    pub patch: String,
}

impl Font {
    /// A font with the default values (`fontdef_c::Default`).
    pub fn new(name: String) -> Font {
        Font {
            name,
            kind: FontKind::Patch,
            patches: Vec::new(),
            missing_patch: String::new(),
            image_name: String::new(),
        }
    }
}
