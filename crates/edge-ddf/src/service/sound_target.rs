use edge_core::domain::{Definitions, Sound};
use edge_parse::domain::{SourceProblem, same_name};
use log::warn;

use crate::service::entry_target::{EntryTarget, match_field};
use crate::service::value_reader::ValueReader;

impl EntryTarget for Sound {
    const FILE: &str = "sounds.ddf";
    const LABEL: &str = "sound";

    type Notes = ();

    fn models(definitions: &mut Definitions) -> &mut Vec<Sound> {
        &mut definitions.sounds
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<Sound, SourceProblem> {
        let message = "New sound entry is missing a name!";
        let name = reader.name_or(name, message, "SOUND_WITH_NO_NAME")?;
        Ok(Sound::new(name))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    fn find(models: &[Sound], new: &Sound) -> Option<usize> {
        models.iter().position(|model| same_name(&model.name, &new.name))
    }

    fn reset(&mut self, new: Sound) {
        *self = Sound { name: std::mem::take(&mut self.name), ..new };
    }

    /// Sounds are never forgotten.
    fn clear_all(_sounds: &mut Vec<Sound>) {
        warn!("Ignoring #CLEARALL in sounds.ddf");
    }

    fn set(
        &mut self,
        _notes: &mut (),
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        match_field!(field, {
            "LUMP_NAME" => self.lump_name = reader.lump_name(value)?,
            // `DDF_MainGetString`:
            // -KM- 1998/07/31 Needed a string argument.  Based on DDF_MainGetNumeric.
            // -AJA- 2000/02/09: Free any existing string (potential memory leak).
            // -ACB- 2004/07/26: Use epi::strent_c
            "FILE_NAME" => self.file_name = value.to_owned(),
            "SINGULAR" => reader.read_integer(value, &mut self.singularity)?,
            "PRIORITY" => reader.read_integer(value, &mut self.priority)?,
            "VOLUME" => self.volume = reader.percent(value)?,
            "LOOP" => self.looping = reader.boolean(value)?,
            "PRECIOUS" => self.precious = reader.boolean(value)?,
            "MAX_DISTANCE" => self.max_distance = reader.float(value)?,
            // -AJA- ignore these for backwards compatibility
            "BITS" | "STEREO" => {},
        })
    }

    fn finish(
        &mut self,
        _notes: &mut (),
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        if self.lump_name.is_empty() && self.file_name.is_empty() {
            return Err(reader.problem("Missing LUMP_NAME or FILE_NAME for sound."));
        }
        Ok(())
    }
}
