use edge_core::domain::{Definitions, Font, FontKind, FontPatch};
use edge_parse::domain::{SourceProblem, find_choice, leading_integer, same_name};
use log::warn;

use crate::service::entry_target::{EntryTarget, match_field};
use crate::service::value_reader::{ValueReader, decode_brackets};

impl EntryTarget for Font {
    const FILE: &str = "fonts.ddf";
    const LABEL: &str = "font";
    const UNKNOWN_FIELD_IS_ERROR: bool = true;

    type Notes = ();

    fn models(definitions: &mut Definitions) -> &mut Vec<Font> {
        &mut definitions.fonts
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<Font, SourceProblem> {
        let name = reader.name_or(name, "New font entry is missing a name!", "FONT_WITH_NO_NAME")?;
        Ok(Font::new(name))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    fn find(models: &[Font], new: &Font) -> Option<usize> {
        models.iter().position(|model| same_name(&model.name, &new.name))
    }

    fn reset(&mut self, new: Font) {
        *self = Font { name: std::mem::take(&mut self.name), ..new };
    }

    /// Fonts are never forgotten.
    fn clear_all(_fonts: &mut Vec<Font>) {
        warn!("Ignoring #CLEARALL in fonts.ddf");
    }

    fn set(
        &mut self,
        _notes: &mut (),
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        match_field!(field, {
            "TYPE" => {
                let kinds = [("PATCH", FontKind::Patch), ("IMAGE", FontKind::Image)];
                self.kind = find_choice(value, &kinds)
                    .ok_or_else(|| reader.problem(format!("Unknown font type: {value}")))?;
            },
            // add to list
            "PATCHES" => self.patches.insert(0, font_patch(value, reader)?),
            "IMAGE" => self.image_name = value.to_owned(),
            "MISSING_PATCH" => self.missing_patch = value.to_owned(),
        })
    }

    fn finish(&mut self, _notes: &mut (), reader: &ValueReader) -> Result<(), SourceProblem> {
        if self.kind == FontKind::Patch && self.patches.is_empty() {
            return Err(reader.problem("Missing font patch list."));
        }
        // FIXME: check FNTYP_Image
        Ok(())
    }
}

/// Formats: PATCH123("x"), PATCH065(65),
///          PATCH456("a" : "z"), PATCH033(33:111).
/// (`DDF_FontGetPatch`)
fn font_patch(text: &str, reader: &ValueReader) -> Result<FontPatch, SourceProblem> {
    let Some((patch, range)) = decode_brackets(text, 100) else {
        return Err(reader.problem(format!("Malformed font patch: {text}")));
    };
    // find dividing colon.  A single colon is the character itself.
    let (first, last) = match range.split_once(':').filter(|_| range.len() > 1) {
        Some((first_text, last_text)) => {
            let (first, last) = (font_character(first_text), font_character(last_text));
            if first > last {
                let message = format!("Bad character range: {first_text} > {last_text}");
                return Err(reader.problem(message));
            }
            (first, last)
        }
        None => (font_character(range), font_character(range)),
    };
    Ok(FontPatch { first, last, patch: patch.to_owned() })
}

/// A character, or the number of one (`FontParseCharacter`).
fn font_character(text: &str) -> i32 {
    // the main parser strips out all the " quotes
    if text.chars().take_while(char::is_ascii_digit).count() >= 2 {
        return leading_integer(text, 10);
    }
    // The characters of a text are bytes, and signed in C++.
    text.chars().next().map_or(0, |c| i32::from(c as u8 as i8))
}
