use edge_core::domain::Definitions;
use edge_parse::domain::{SourceProblem, Strictness};

use crate::domain::DefFile;
use crate::service::value_reader::ValueReader;

/// A model which can be created from the entries of a file.
pub trait EntryTarget: Clone {
    /// For the message about an unknown field, such as `anims.ddf`.
    const FILE: &str;
    /// For the message about an unknown entry, such as `switch`.
    const LABEL: &str;
    /// An unknown field is an error, and not only a warning.
    const UNKNOWN_FIELD_IS_ERROR: bool = false;
    /// A model which is changed again becomes the last one.
    const MOVES_TO_END: bool = false;

    /// What is remembered from one field to the next, and is not part of the
    /// model.
    type Notes: Default;

    /// The list of these models.
    fn models(definitions: &mut Definitions) -> &mut Vec<Self>;

    /// A model with default values.
    fn with_name(name: &str, reader: &ValueReader) -> Result<Self, SourceProblem>;

    /// The name of the entry in messages.
    fn shown_name(&self, entry_name: &str) -> String;

    /// The position of the model which an entry changes.  `new` has the name of the
    /// entry.
    fn find(models: &[Self], new: &Self) -> Option<usize>;

    /// Sets everything except the name to the values of `new`.
    fn reset(&mut self, new: Self);

    /// The entry changes this model and does not replace it.  `new` has the name of
    /// the entry.
    fn extend(&mut self, _new: &Self) {}

    /// Forgets all models, for `#CLEARALL`.
    fn clear_all(models: &mut Vec<Self>) {
        models.clear();
    }

    /// Called for each value of a field.  Returns false if there is no such field.
    fn set(
        &mut self,
        notes: &mut Self::Notes,
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem>;

    /// Checks the finished entry.
    fn finish(
        &mut self,
        _notes: &mut Self::Notes,
        _reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        Ok(())
    }

    /// Stores what does not belong into the list of these models.
    fn store(_notes: Self::Notes, _definitions: &mut Definitions) {}
}

/// Changes a list of models as described at [`DefFile`].
pub fn apply_entries<T: EntryTarget>(
    file: &DefFile,
    strictness: Strictness,
    definitions: &mut Definitions,
) -> Result<(), SourceProblem> {
    if file.clear_all {
        T::clear_all(T::models(definitions));
    }
    for entry in &file.entries {
        let reader = ValueReader::new(file, entry, strictness, definitions);
        let new = T::with_name(&entry.name, &reader)?;
        let name = new.shown_name(&entry.name);
        let missing = reader.problem(format!("Unknown {} to extend: {name}", T::LABEL));

        let models = T::models(definitions);
        let position = match T::find(models, &new) {
            Some(i) => {
                // replaces an existing entry
                if entry.extends {
                    models[i].extend(&new);
                } else {
                    models[i].reset(new);
                }
                if T::MOVES_TO_END {
                    models[i..].rotate_left(1);
                    models.len() - 1
                } else {
                    i
                }
            }
            None if entry.extends => return Err(missing),
            // not found, create a new one
            None => {
                models.push(new);
                models.len() - 1
            }
        };

        // The values can name all definitions, including this one.  So it stays in
        // the list, and a copy is changed.
        let mut model = models[position].clone();
        let mut notes = T::Notes::default();
        let mut reader = ValueReader::new(file, entry, strictness, definitions);
        reader.set_position(position);
        for field in &entry.fields {
            let count = field.values.len();
            for (i, value) in field.values.iter().enumerate() {
                reader.go_to(value.line, i, field.finished && i + 1 == count);
                if model.set(&mut notes, &field.name, &value.text, &reader)? {
                    continue;
                }
                let message = format!("Unknown {} command: {}", T::FILE, field.name);
                if T::UNKNOWN_FIELD_IS_ERROR {
                    return Err(reader.problem(message));
                }
                reader.tolerate(message)?;
            }
        }
        reader.go_to(entry.line, 0, false);
        model.finish(&mut notes, &reader)?;

        T::models(definitions)[position] = model;
        T::store(notes, definitions);
    }
    Ok(())
}

/// Runs the code for the field with this name, and returns `Ok(true)`.  Returns
/// `Ok(false)` from the function if there is none.  Spaces and underscores in the
/// names make no difference.
macro_rules! match_field {
    ($field:expr, { $($($name:literal)|+ => $action:expr,)+ }) => {{
        let field: &str = $field;
        $(if $(edge_parse::domain::same_name(field, $name))||+ {
            $action;
            return Ok(true);
        })+
        Ok(false)
    }};
}

pub(crate) use match_field;

/// The name of a field inside a group: `SPEED_UP` for `FLOOR.SPEED_UP` and the
/// group `FLOOR`.  The name of the group must be written exactly like this.
pub fn field_of_group<'a>(field: &'a str, group: &str) -> Option<&'a str> {
    let rest = field.strip_prefix(group)?.strip_prefix('.')?;
    rest.starts_with(|c: char| c.is_ascii_alphanumeric()).then_some(rest)
}
