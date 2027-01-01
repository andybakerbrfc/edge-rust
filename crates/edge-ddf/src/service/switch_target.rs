use edge_core::domain::{Definitions, Switch};
use edge_parse::domain::{SourceProblem, same_name};

use crate::service::entry_target::{EntryTarget, match_field};
use crate::service::value_reader::ValueReader;

impl EntryTarget for Switch {
    const FILE: &str = "switch.ddf";
    const LABEL: &str = "switch";

    type Notes = ();

    fn models(definitions: &mut Definitions) -> &mut Vec<Switch> {
        &mut definitions.switches
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<Switch, SourceProblem> {
        let message = "New switch entry is missing a name!";
        let name = reader.name_or(name, message, "SWITCH_WITH_NO_NAME")?;
        Ok(Switch::new(name))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    fn find(models: &[Switch], new: &Switch) -> Option<usize> {
        models.iter().position(|model| same_name(&model.name, &new.name))
    }

    fn reset(&mut self, new: Switch) {
        *self = Switch { name: std::mem::take(&mut self.name), ..new };
    }

    fn set(
        &mut self,
        _notes: &mut (),
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        match_field!(field, {
            "ON_TEXTURE" => self.on_texture = reader.lump_name(value)?,
            "OFF_TEXTURE" => self.off_texture = reader.lump_name(value)?,
            "ON_SOUND" | "SOUND" => self.on_sound = reader.sound_name(value)?,
            "OFF_SOUND" => self.off_sound = reader.sound_name(value)?,
            "TIME" => reader.read_time(value, &mut self.time)?,
        })
    }

    fn finish(
        &mut self,
        _notes: &mut (),
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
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
