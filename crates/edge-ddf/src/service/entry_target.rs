use edge_core::domain::Sound;
use edge_parse::domain::{SourceProblem, Strictness, same_name};

use crate::domain::DefFile;
use crate::service::value_reader::ValueReader;

/// A model which can be created from the entries of a file.
pub trait EntryTarget: Sized {
    /// For the message about an unknown field, such as `anims.ddf`.
    const FILE: &str;
    /// For the message about an unknown entry, such as `switch`.
    const LABEL: &str;
    /// All fields.  Spaces and underscores in their names make no difference.
    const FIELDS: &[&str];

    /// A model with default values.
    fn with_name(name: &str, reader: &ValueReader) -> Result<Self, SourceProblem>;

    /// Both have the same name.
    fn is_same(&self, other: &Self) -> bool;

    /// Sets everything except the name to its default value.
    fn reset(&mut self);

    /// Forgets all models, for `#CLEARALL`.
    fn clear_all(models: &mut Vec<Self>) {
        models.clear();
    }

    /// Called for each value of a field.  `field` is one of `FIELDS`.
    fn set(&mut self, field: &str, value: &str, reader: &ValueReader)
    -> Result<(), SourceProblem>;

    /// Checks the finished entry.
    fn finish(&mut self, reader: &ValueReader) -> Result<(), SourceProblem>;
}

/// Changes a list of models as described at [`DefFile`].  `sounds` are those which
/// the values can name.
pub fn apply_entries<T: EntryTarget>(
    file: &DefFile,
    strictness: Strictness,
    sounds: &[Sound],
    models: &mut Vec<T>,
) -> Result<(), SourceProblem> {
    if file.clear_all {
        T::clear_all(models);
    }
    for entry in &file.entries {
        let mut reader = ValueReader::new(file, entry, strictness, sounds);
        let new = T::with_name(&entry.name, &reader)?;
        let old = models.iter().position(|model| model.is_same(&new));
        let model = match old {
            Some(i) => {
                // replaces an existing entry
                if !entry.extends {
                    models[i].reset();
                }
                &mut models[i]
            }
            None if entry.extends => {
                let message = format!("Unknown {} to extend: {}", T::LABEL, entry.name);
                return Err(reader.problem(message));
            }
            // not found, create a new one
            None => {
                models.push(new);
                models.last_mut().expect("it was just added")
            }
        };

        for field in &entry.fields {
            let known = T::FIELDS.iter().find(|name| same_name(name, &field.name));
            for value in &field.values {
                reader.go_to(value.line);
                match known {
                    Some(name) => model.set(name, &value.text, &reader)?,
                    None => {
                        let message = format!("Unknown {} command: {}", T::FILE, field.name);
                        reader.tolerate(message)?;
                    }
                }
            }
        }

        reader.go_to(entry.line);
        model.finish(&reader)?;
    }
    Ok(())
}
