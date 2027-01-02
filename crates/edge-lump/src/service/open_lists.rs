//! Finds the kind of a lump by its name and the markers around it.

use std::path::Path;

use log::warn;

use crate::domain::{ArchiveEntry, ArchiveKind, LumpKind, LumpList, LumpName};

/// Lists between two markers: the names of the markers, and the kind of the
/// lumps between them.  When lists overlap, a lump is in all of them, and the
/// last one here decides its kind.
const LISTS: [(&str, &str, LumpKind, LumpList); LumpList::COUNT] = [
    ("S_START", "S_END", LumpKind::Sprite, LumpList::Sprites),
    ("F_START", "F_END", LumpKind::Flat, LumpList::Flats),
    ("P_START", "P_END", LumpKind::Patch, LumpList::Patches),
    ("C_START", "C_END", LumpKind::Colourmap, LumpList::Colourmaps),
    ("TX_START", "TX_END", LumpKind::Texture, LumpList::Textures),
    ("HI_START", "HI_END", LumpKind::HighResolution, LumpList::HighResolution),
];

/// If lax syntax match, fix up to standard syntax.
const MARKER_ALIASES: [(&str, &str); 6] = [
    ("SS_START", "S_START"),
    ("SS_END", "S_END"),
    ("FF_START", "F_START"),
    ("FF_END", "F_END"),
    ("PP_START", "P_START"),
    ("PP_END", "P_END"),
];

/// Is the name a dummy sprite/flat/patch marker ?
const INNER_MARKERS: [&str; 9] = [
    "S1_START", "S2_START", "S3_START", "F1_START", "F2_START", "F3_START", "P1_START",
    "P2_START", "P3_START",
];

/// -KM- 1999/01/31 Order is important, Languages are loaded before sfx, etc...
/// (the order in which the engine reads them; it does not matter here)
const DEFINITIONS: [&str; 17] = [
    "DDFLANG",
    "DDFSFX",
    "DDFCOLM",  // -AJA- 1999/07/09.
    "DDFIMAGE", // -AJA- 2004/11/18
    "DDFFONT",  // -AJA- 2004/11/13
    "DDFSTYLE", // -AJA- 2004/11/14
    "DDFATK",
    "DDFWEAP",
    "DDFTHING",
    "DDFPLAY",
    "DDFLINE",
    "DDFSECT",
    "DDFSWTH",
    "DDFANIM",
    "DDFGAME",
    "DDFLEVL",
    "RSCRIPT", // -AJA- 2000/04/21.
];

/// What a lump is, and the lists which contain it.
pub(super) struct Classified {
    pub(super) name: LumpName,
    pub(super) kind: LumpKind,
    pub(super) lists: Vec<LumpList>,
}

impl Classified {
    fn not_in_a_list(name: LumpName, kind: LumpKind) -> Classified {
        Classified { name, kind, lists: Vec::new() }
    }
}

/// The lists of [`LISTS`] which have started but not ended.
#[derive(Default)]
pub(super) struct OpenLists([bool; LISTS.len()]);

impl OpenLists {
    /// Looks at the next lump in an archive.
    pub(super) fn classify(
        &mut self,
        entry: &ArchiveEntry,
        archive: ArchiveKind,
    ) -> Classified {
        let mut name = LumpName::from_raw(entry.raw_name);

        // -- handle special names --

        // These must be in upper case in the file, unlike the markers.
        let is_upper_case = name.as_bytes() == entry.name_in_file();
        if is_upper_case {
            match name.as_bytes() {
                b"PLAYPAL" | b"PNAMES" | b"TEXTURE1" | b"TEXTURE2" => {
                    return Classified::not_in_a_list(name, LumpKind::TextureData);
                }
                b"COALAPI" | b"COALHUDS" | b"ANIMATED" | b"SWITCHES" => {
                    return Classified::not_in_a_list(name, LumpKind::Definition);
                }
                // -KM- 1998/12/16 Load DDF/RSCRIPT file from wad.
                _ if matches!(archive, ArchiveKind::AddOn | ArchiveKind::SingleLump)
                    && is_one_of(name, &DEFINITIONS) =>
                {
                    return Classified::not_in_a_list(name, LumpKind::Definition);
                }
                _ => {}
            }
        }

        // Is the name a skin specifier ?
        if name.as_bytes().starts_with(b"S_SKIN") {
            return Classified::not_in_a_list(name, LumpKind::Marker);
        }

        // -- handle sprite, flat & patch lists --

        // fix up flag to standard syntax
        if let Some((_, normal)) = MARKER_ALIASES.iter().find(|(alias, _)| is(name, alias)) {
            name = LumpName::new(normal).expect("marker names are short");
        }
        for ((start, end, ..), open) in LISTS.iter().zip(&mut self.0) {
            if is(name, start) {
                *open = true;
                return Classified::not_in_a_list(name, LumpKind::Marker);
            }
            if is(name, end) {
                if !*open {
                    warn!("Unexpected {end} marker in wad.");
                }
                *open = false;
                return Classified::not_in_a_list(name, LumpKind::Marker);
            }
        }

        // ignore zero size lumps or dummy markers
        if entry.size == 0 || is_one_of(name, &INNER_MARKERS) {
            return Classified::not_in_a_list(name, LumpKind::Normal);
        }
        let mut result = Classified::not_in_a_list(name, LumpKind::Normal);
        for ((_, _, kind, list), open) in LISTS.iter().zip(&self.0) {
            if *open {
                result.kind = *kind;
                result.lists.push(*list);
            }
        }
        result
    }

    pub(super) fn warn_if_open(&self, archive: &Path) {
        for ((_, end, ..), open) in LISTS.iter().zip(&self.0) {
            if *open {
                warn!("Missing {end} marker in {}.", archive.display());
            }
        }
    }
}

fn is(name: LumpName, text: &str) -> bool {
    name.as_bytes() == text.as_bytes()
}

fn is_one_of(name: LumpName, texts: &[&str]) -> bool {
    texts.iter().any(|text| is(name, text))
}
