/// source animation definition
///
/// -KM- 98/07/31 Anims.ddf
///
/// Floor/ceiling animation sequences, defined by first and last frame,
/// i.e. the flat (64x64 tile) name or texture name to be used.
///
/// The full animation sequence is given using all the flats between
/// the start and end entry, in the order found in the WAD file.
///
/// (`animdef_c`)
#[derive(Clone, Debug, PartialEq)]
pub struct Animation {
    pub name: String,
    pub kind: AnimationKind,
    /// The names of all pictures.  If there are any, `first` and `last` are not
    /// used.
    ///
    /// -AJA- 2004/10/27: new SEQUENCE command for anims
    pub sequence: Vec<String>,
    /// first and last names in TEXTURE1/2 lump
    pub first: String,
    pub last: String,
    /// how many 1/35s ticks each frame lasts
    pub speed: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AnimationKind {
    Flat,
    Texture,
    Graphic,
}

impl Animation {
    /// An animation with the default values (`animdef_c::Default`).
    pub fn new(name: String) -> Animation {
        Animation {
            name,
            kind: AnimationKind::Texture,
            sequence: Vec::new(),
            first: String::new(),
            last: String::new(),
            speed: 8,
        }
    }
}
