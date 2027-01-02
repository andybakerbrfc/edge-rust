use edge_core::domain::{Colourmap, ColourmapSpecial, Definitions};
use edge_parse::domain::{FlagChange, FlagName, SourceProblem, find_flag, same_name};
use log::warn;

use crate::service::entry_target::{EntryTarget, match_field};
use crate::service::value_reader::ValueReader;

/// `colmap_specials`
const SPECIALS: &[FlagName<ColourmapSpecial>] = &[
    FlagName("FLASH", ColourmapSpecial::NO_FLASH, false),
    FlagName("WHITEN", ColourmapSpecial::WHITEN, true),
    // -AJA- backwards compatibility cruft...
    FlagName("SKY", ColourmapSpecial::NONE, true),
];

impl EntryTarget for Colourmap {
    const FILE: &str = "colmap.ddf";
    const LABEL: &str = "colormap";

    type Notes = ();

    fn models(definitions: &mut Definitions) -> &mut Vec<Colourmap> {
        &mut definitions.colourmaps
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<Colourmap, SourceProblem> {
        let message = "New colormap entry is missing a name!";
        Ok(Colourmap::new(reader.name_or(name, message, "COLORMAP_WITH_NO_NAME")?))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    fn find(models: &[Colourmap], new: &Colourmap) -> Option<usize> {
        models.iter().position(|model| same_name(&model.name, &new.name))
    }

    fn reset(&mut self, new: Colourmap) {
        *self = Colourmap { name: std::mem::take(&mut self.name), ..new };
    }

    /// Colourmaps are never forgotten.
    fn clear_all(_colourmaps: &mut Vec<Colourmap>) {
        warn!("Ignoring #CLEARALL in colormap.ddf");
    }

    fn set(
        &mut self,
        _notes: &mut (),
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        match_field!(field, {
            // -AJA- backwards compatibility cruft...
            "PRIORITY" => {},
            "LUMP" => self.lump_name = reader.lump_name(value)?,
            "START" => reader.read_integer(value, &mut self.start)?,
            "LENGTH" => reader.read_integer(value, &mut self.length)?,
            // `DDF_ColmapGetSpecial`
            "SPECIAL" => match find_flag(value, SPECIALS) {
                Some(FlagChange::Set(flag)) => self.special.set(flag, true),
                Some(FlagChange::Clear(flag)) => self.special.set(flag, false),
                _ => reader.tolerate(format!("DDF_ColmapGetSpecial: Unknown Special: {value}"))?,
            },
            "GL_COLOUR" => self.gl_colour = reader.colour(value)?,
        })
    }

    fn finish(&mut self, _notes: &mut (), reader: &ValueReader) -> Result<(), SourceProblem> {
        if self.start < 0 {
            reader.tolerate(format!("Bad START value for colmap: {}", self.start))?;
            self.start = 0;
        }
        // don't need a length when using GL_COLOUR
        if !self.lump_name.is_empty() && self.length <= 0 {
            reader.tolerate(format!("Bad LENGTH value for colmap: {}", self.length))?;
            self.length = 1;
        }
        if self.lump_name.is_empty() && self.gl_colour.is_none() {
            return Err(reader.problem("Colourmap entry missing LUMP or GL_COLOUR."));
        }
        Ok(())
    }
}
