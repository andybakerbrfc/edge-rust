use edge_core::domain::Switch;
use edge_parse::domain::{SourceProblem, same_name};

use crate::service::entry_target::EntryTarget;
use crate::service::value_reader::ValueReader;

impl EntryTarget for Switch {
    const FILE: &str = "switch.ddf";
    const LABEL: &str = "switch";
    const FIELDS: &[&str] = &[
        "ON_TEXTURE",
        "OFF_TEXTURE",
        "ON_SOUND",
        "OFF_SOUND",
        "TIME",
        // -AJA- backwards compatibility cruft...
        "SOUND",
    ];

    fn with_name(name: &str, reader: &ValueReader) -> Result<Switch, SourceProblem> {
        if name.is_empty() {
            reader.tolerate("New switch entry is missing a name!")?;
            return Ok(Switch::new("SWITCH_WITH_NO_NAME".to_owned()));
        }
        Ok(Switch::new(name.to_owned()))
    }

    fn is_same(&self, other: &Switch) -> bool {
        same_name(&self.name, &other.name)
    }

    fn reset(&mut self) {
        *self = Switch::new(std::mem::take(&mut self.name));
    }

    fn set(
        &mut self,
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        match field {
            "ON_TEXTURE" => self.on_texture = reader.lump_name(value)?,
            "OFF_TEXTURE" => self.off_texture = reader.lump_name(value)?,
            "ON_SOUND" | "SOUND" => self.on_sound = reader.sound_name(value)?,
            "OFF_SOUND" => self.off_sound = reader.sound_name(value)?,
            "TIME" => self.time = reader.time(value)?.unwrap_or(self.time),
            _ => unreachable!("{field} is not in FIELDS"),
        }
        Ok(())
    }

    fn finish(&mut self, reader: &ValueReader) -> Result<(), SourceProblem> {
        if self.on_texture.is_empty() {
            return Err(reader.problem("Missing first name for switch."));
        }
        if self.off_texture.is_empty() {
            return Err(reader.problem("Missing last name for switch."));
        }
        if self.time <= 0 {
            return Err(reader.problem(format!("Bad time value for switch: {}", self.time)));
        }
        Ok(())
    }
}
