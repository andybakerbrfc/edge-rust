use edge_core::domain::Sound;
use edge_parse::domain::{SourceProblem, same_name};
use log::warn;

use crate::service::entry_target::EntryTarget;
use crate::service::value_reader::ValueReader;

impl EntryTarget for Sound {
    const FILE: &str = "sounds.ddf";
    const LABEL: &str = "sound";
    const FIELDS: &[&str] = &[
        "LUMP_NAME",
        "FILE_NAME",
        "SINGULAR",
        "PRIORITY",
        "VOLUME",
        "LOOP",
        "PRECIOUS",
        "MAX_DISTANCE",
        // -AJA- ignore these for backwards compatibility
        "BITS",
        "STEREO",
    ];

    fn with_name(name: &str, reader: &ValueReader) -> Result<Sound, SourceProblem> {
        if name.is_empty() {
            reader.tolerate("New sound entry is missing a name!")?;
            return Ok(Sound::new("SOUND_WITH_NO_NAME".to_owned()));
        }
        Ok(Sound::new(name.to_owned()))
    }

    fn is_same(&self, other: &Sound) -> bool {
        same_name(&self.name, &other.name)
    }

    fn reset(&mut self) {
        *self = Sound::new(std::mem::take(&mut self.name));
    }

    /// Sounds are never forgotten.
    fn clear_all(_sounds: &mut Vec<Sound>) {
        warn!("Ignoring #CLEARALL in sounds.ddf");
    }

    fn set(
        &mut self,
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        match field {
            "LUMP_NAME" => self.lump_name = reader.lump_name(value)?,
            // `DDF_MainGetString`:
            // -KM- 1998/07/31 Needed a string argument.  Based on DDF_MainGetNumeric.
            // -AJA- 2000/02/09: Free any existing string (potential memory leak).
            // -ACB- 2004/07/26: Use epi::strent_c
            "FILE_NAME" => self.file_name = value.to_owned(),
            "SINGULAR" => self.singularity = reader.integer(value)?.unwrap_or(self.singularity),
            "PRIORITY" => self.priority = reader.integer(value)?.unwrap_or(self.priority),
            "VOLUME" => self.volume = reader.percent(value)?,
            "LOOP" => self.looping = reader.boolean(value)?,
            "PRECIOUS" => self.precious = reader.boolean(value)?,
            "MAX_DISTANCE" => self.max_distance = reader.float(value)?,
            "BITS" | "STEREO" => {}
            _ => unreachable!("{field} is not in FIELDS"),
        }
        Ok(())
    }

    fn finish(&mut self, reader: &ValueReader) -> Result<(), SourceProblem> {
        if self.lump_name.is_empty() && self.file_name.is_empty() {
            return Err(reader.problem("Missing LUMP_NAME or FILE_NAME for sound."));
        }
        Ok(())
    }
}
