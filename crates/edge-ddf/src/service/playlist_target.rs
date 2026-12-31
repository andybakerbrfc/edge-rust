use edge_core::domain::{MusicFormat, MusicSource, PlaylistEntry};
use edge_parse::domain::{SourceProblem, leading_integer};

use crate::service::entry_target::EntryTarget;
use crate::service::value_reader::ValueReader;

impl EntryTarget for PlaylistEntry {
    const FILE: &str = "playlist.ddf";
    const LABEL: &str = "playlist";
    const FIELDS: &[&str] = &["MUSICINFO"];

    fn with_name(name: &str, reader: &ValueReader) -> Result<PlaylistEntry, SourceProblem> {
        let number = leading_integer(name, 10);
        if number <= 0 {
            return Err(reader.problem(format!("Bad music number in playlist.ddf: {name}")));
        }
        Ok(PlaylistEntry::new(number))
    }

    fn is_same(&self, other: &PlaylistEntry) -> bool {
        self.number == other.number
    }

    fn reset(&mut self) {
        *self = PlaylistEntry::new(self.number);
    }

    /// Parses the music information given: `format:source:info`
    /// (`DDF_MusicParseInfo`).
    fn set(
        &mut self,
        _field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        let (format, rest) = split_part(value, reader)?;
        self.format = match format.to_ascii_uppercase().as_str() {
            "UNKNOWN" => MusicFormat::Unknown,
            "CD" => MusicFormat::Cd,
            "MIDI" => MusicFormat::Midi,
            "MUS" => MusicFormat::Mus,
            "OGG" => MusicFormat::Ogg,
            "MP3" => MusicFormat::Mp3,
            _ => {
                let message = format!("DDF_MusicParseInfo: Unknown music type: '{format}'");
                return Err(reader.problem(message));
            }
        };

        // Data Type
        let (source, rest) = split_part(rest, reader)?;
        self.source = match source.to_ascii_uppercase().as_str() {
            "UNKNOWN" => MusicSource::Unknown,
            "TRACK" => MusicSource::Track,
            "LUMP" => MusicSource::Lump,
            "FILE" => MusicSource::File,
            _ => {
                let message = format!("DDF_MusicParseInfo: Unknown music info: '{source}'");
                return Err(reader.problem(message));
            }
        };

        // Remained is the string reference: filename/lumpname/track-number
        self.info = rest.to_owned();
        Ok(())
    }

    fn finish(&mut self, _reader: &ValueReader) -> Result<(), SourceProblem> {
        // nothing needed
        Ok(())
    }
}

/// The text before the first `:`, and the one after it.
///
/// -AJA- terminate charbuff with trailing \0.
///
/// Rust needs neither the buffer nor the zero.  Its size is still the limit.
fn split_part<'a>(
    text: &'a str,
    reader: &ValueReader,
) -> Result<(&'a str, &'a str), SourceProblem> {
    let length = text.chars().position(|c| c == ':');
    if length.unwrap_or(text.chars().count()) >= 255 {
        return Err(reader.problem("DDF_MusicParseInfo: Music info too big"));
    }
    text.split_once(':')
        .ok_or_else(|| reader.problem("DDF_MusicParseInfo: Premature end of music info"))
}
