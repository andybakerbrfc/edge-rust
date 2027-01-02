/// One piece of music (`pl_entry_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct PlaylistEntry {
    /// At least 1.
    ///
    /// -AJA- playlist number 0 reserved to mean "no music"
    pub number: i32,
    pub format: MusicFormat,
    pub source: MusicSource,
    /// The name of the file or lump, or the number of the track.
    pub info: String,
}

/// `musictype_t`
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MusicFormat {
    Unknown,
    Cd,
    Midi,
    Mus,
    Ogg,
    Mp3,
}

/// `musicinftype_e`
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MusicSource {
    Unknown,
    Track,
    Lump,
    File,
}

impl PlaylistEntry {
    /// An entry with the default values (`pl_entry_c::Default`).
    pub fn new(number: i32) -> PlaylistEntry {
        PlaylistEntry {
            number,
            format: MusicFormat::Unknown,
            source: MusicSource::Unknown,
            info: String::new(),
        }
    }
}
