use crate::domain::DefError;

/// The kinds of definitions.  Each has its own files and lumps.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DefKind {
    Languages,
    Sounds,
    Colourmaps,
    Images,
    Fonts,
    Styles,
    Attacks,
    Weapons,
    Things,
    Playlists,
    Lines,
    Sectors,
    Switches,
    Animations,
    Games,
    Levels,
}

impl DefKind {
    /// All kinds, in the order in which they must be read.
    ///
    /// -KM- 1999/01/31 Order is important, Languages are loaded before sfx, etc...
    ///
    /// -AJA- the order here may look strange.  Since DDF files
    /// have dependencies between them, it makes more sense to
    /// load all lumps of a certain type together (e.g. all
    /// DDFSFX lumps before all the DDFTHING lumps).
    pub const ALL: [DefKind; 16] = [
        DefKind::Languages,
        DefKind::Sounds,
        DefKind::Colourmaps, // -AJA- 1999/07/09.
        DefKind::Images,     // -AJA- 2004/11/18
        DefKind::Fonts,      // -AJA- 2004/11/13
        DefKind::Styles,     // -AJA- 2004/11/14
        DefKind::Attacks,
        DefKind::Weapons,
        DefKind::Things,
        DefKind::Playlists,
        DefKind::Lines,
        DefKind::Sectors,
        DefKind::Switches,
        DefKind::Animations,
        DefKind::Games,
        DefKind::Levels,
    ];

    /// The marker at the start of a file, the lump and the file.
    fn names(self) -> (&'static str, &'static str, &'static str) {
        match self {
            DefKind::Languages => ("LANGUAGES", "DDFLANG", "language.ldf"),
            DefKind::Sounds => ("SOUNDS", "DDFSFX", "sounds.ddf"),
            DefKind::Colourmaps => ("COLOURMAPS", "DDFCOLM", "colmap.ddf"),
            DefKind::Images => ("IMAGES", "DDFIMAGE", "images.ddf"),
            DefKind::Fonts => ("FONTS", "DDFFONT", "fonts.ddf"),
            DefKind::Styles => ("STYLES", "DDFSTYLE", "styles.ddf"),
            DefKind::Attacks => ("ATTACKS", "DDFATK", "attacks.ddf"),
            DefKind::Weapons => ("WEAPONS", "DDFWEAP", "weapons.ddf"),
            DefKind::Things => ("THINGS", "DDFTHING", "things.ddf"),
            DefKind::Playlists => ("PLAYLISTS", "DDFPLAY", "playlist.ddf"),
            DefKind::Lines => ("LINES", "DDFLINE", "lines.ddf"),
            DefKind::Sectors => ("SECTORS", "DDFSECT", "sectors.ddf"),
            DefKind::Switches => ("SWITCHES", "DDFSWTH", "switch.ddf"),
            DefKind::Animations => ("ANIMATIONS", "DDFANIM", "anims.ddf"),
            DefKind::Games => ("GAMES", "DDFGAME", "games.ddf"),
            DefKind::Levels => ("LEVELS", "DDFLEVL", "levels.ddf"),
        }
    }

    /// `THINGS` for a file which starts with `<THINGS>`.
    pub fn marker(self) -> &'static str {
        self.names().0
    }

    pub fn lump_name(self) -> &'static str {
        self.names().1
    }

    pub fn file_name(self) -> &'static str {
        self.names().2
    }

    /// Finds the kind of a file by its marker (`DDF_GetLumpNameForFile`).
    pub fn detect(text: &[u8]) -> Result<DefKind, DefError> {
        let mut rest = text.iter().copied();
        while let Some(c) = rest.next() {
            match c {
                // skip directives too
                b'/' | b'#' => {
                    rest.find(|c| matches!(c, b'\n' | b'\r'));
                }
                b'[' => break,
                b'<' => {
                    // found start of <XYZ> tag, read it in
                    let marker: String = rest
                        .take_while(|&c| c != b'>')
                        .take(38)
                        .map(|c| char::from(c.to_ascii_uppercase()))
                        .collect();
                    if marker.is_empty() {
                        break;
                    }
                    return DefKind::ALL
                        .into_iter()
                        .find(|kind| kind.marker() == marker)
                        .ok_or(DefError::UnknownMarker(marker));
                }
                _ => {}
            }
        }
        Err(DefError::MissingMarker)
    }
}
