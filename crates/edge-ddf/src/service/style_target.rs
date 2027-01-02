use edge_core::domain::{BackgroundStyle, Definitions, SoundStyle, Style, StyleSpecial, TextStyle};
use edge_parse::domain::{FlagChange, FlagName, SourceProblem, find_flag, same_name};
use log::warn;

use crate::service::entry_target::{EntryTarget, field_of_group, match_field};
use crate::service::value_reader::ValueReader;

/// `style_specials`
const SPECIALS: &[FlagName<StyleSpecial>] = &[
    FlagName("TILED", StyleSpecial::TILED, true),
    FlagName("TILED_NOSCALE", StyleSpecial::TILED_NO_SCALE, true),
];

impl EntryTarget for Style {
    const FILE: &str = "styles.ddf";
    const LABEL: &str = "style";

    type Notes = ();

    fn models(definitions: &mut Definitions) -> &mut Vec<Style> {
        &mut definitions.styles
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<Style, SourceProblem> {
        let message = "New style entry is missing a name!";
        Ok(Style::new(reader.name_or(name, message, "STYLE_WITH_NO_NAME")?))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    fn find(models: &[Style], new: &Style) -> Option<usize> {
        models.iter().rposition(|model| same_name(&model.name, &new.name))
    }

    fn reset(&mut self, new: Style) {
        *self = Style { name: std::mem::take(&mut self.name), ..new };
    }

    /// Styles are never forgotten.
    fn clear_all(_styles: &mut Vec<Style>) {
        warn!("Ignoring #CLEARALL in styles.ddf");
    }

    fn set(
        &mut self,
        _notes: &mut (),
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        if let Some(field) = field_of_group(field, "BACKGROUND") {
            return set_background(&mut self.background, field, value, reader);
        }
        let texts = [
            ("TEXT", &mut self.text),
            ("ALT", &mut self.alternative),
            ("TITLE", &mut self.title),
            ("HELP", &mut self.help),
        ];
        for (group, style) in texts {
            if let Some(field) = field_of_group(field, group) {
                return set_text(style, field, value, reader);
            }
        }
        if let Some(field) = field_of_group(field, "SOUND") {
            return set_sound(&mut self.sounds, field, value, reader);
        }
        match_field!(field, {
            // `DDF_StyleGetSpecials`
            "SPECIAL" => match find_flag(value, SPECIALS) {
                Some(FlagChange::Set(flag)) => self.special.set(flag, true),
                Some(FlagChange::Clear(flag)) => self.special.set(flag, false),
                _ => reader.tolerate(format!("Unknown style special: {value}"))?,
            },
        })
    }
}

/// `background_commands`
fn set_background(
    style: &mut BackgroundStyle,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        "COLOUR" => style.colour = reader.colour(value)?,
        "TRANSLUCENCY" => style.translucency = reader.percent(value)?,
        "IMAGE" => style.image_name = value.to_owned(),
        "SCALE" => style.scale = reader.float(value)?,
        "ASPECT" => style.aspect = reader.float(value)?,
    })
}

/// `text_commands`
fn set_text(
    style: &mut TextStyle,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        "COLOURMAP" => style.colourmap = Some(reader.colourmap_name(value)?),
        "TRANSLUCENCY" => style.translucency = reader.percent(value)?,
        "FONT" => style.font = Some(reader.font_name(value)?),
        "SCALE" => style.scale = reader.float(value)?,
        "ASPECT" => style.aspect = reader.float(value)?,
    })
}

/// `sound_commands`
fn set_sound(
    style: &mut SoundStyle,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        "BEGIN" => style.begin = reader.sound_name(value)?,
        "END" => style.end = reader.sound_name(value)?,
        "SELECT" => style.select = reader.sound_name(value)?,
        "BACK" => style.back = reader.sound_name(value)?,
        "ERROR" => style.error = reader.sound_name(value)?,
        "MOVE" => style.move_ = reader.sound_name(value)?,
        "SLIDER" => style.slider = reader.sound_name(value)?,
    })
}
