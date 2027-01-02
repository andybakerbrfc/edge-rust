use edge_core::domain::{
    Animation, Attack, Colourmap, Definitions, Font, Game, Image, Level, LineType, PlaylistEntry,
    SectorType, Sound, Style, Switch, ThingType, Weapon,
};
use edge_parse::domain::{ParserOptions, SourceText};

use crate::domain::{DefError, DefFile, DefKind};
use crate::port::InboundDefinitionPort;
use crate::service::DefService;
use crate::service::def_parser::DefParser;
use crate::service::entry_target::apply_entries;
use crate::service::language_target::apply_languages;

/// Splits a text into tokens, and follows the grammar in
/// `docs/edge-ddf-bnf.md`.  It accepts the same files as the C++ version.
pub struct TokenisingDefService {
    definitions: Box<dyn InboundDefinitionPort>,
    options: ParserOptions,
}

impl TokenisingDefService {
    pub fn new(
        definitions: Box<dyn InboundDefinitionPort>,
        options: ParserOptions,
    ) -> TokenisingDefService {
        TokenisingDefService { definitions, options }
    }
}

impl DefService for TokenisingDefService {
    fn load(&self, kind: DefKind) -> Result<Vec<DefFile>, DefError> {
        let sources = self.definitions.sources(kind)?;
        sources.iter().map(|source| self.parse(kind, source)).collect()
    }

    fn parse(&self, kind: DefKind, source: &SourceText) -> Result<DefFile, DefError> {
        Ok(DefParser::new(kind, source, self.options).run()?)
    }

    fn apply(&self, file: &DefFile, definitions: &mut Definitions) -> Result<(), DefError> {
        let strictness = self.options.strictness;
        match file.kind {
            DefKind::Languages => {
                apply_languages(file, strictness, &mut definitions.languages)?;
            }
            DefKind::Sounds => apply_entries::<Sound>(file, strictness, definitions)?,
            DefKind::Colourmaps => apply_entries::<Colourmap>(file, strictness, definitions)?,
            DefKind::Images => apply_entries::<Image>(file, strictness, definitions)?,
            DefKind::Fonts => apply_entries::<Font>(file, strictness, definitions)?,
            DefKind::Styles => apply_entries::<Style>(file, strictness, definitions)?,
            DefKind::Playlists => apply_entries::<PlaylistEntry>(file, strictness, definitions)?,
            DefKind::Switches => apply_entries::<Switch>(file, strictness, definitions)?,
            DefKind::Animations => apply_entries::<Animation>(file, strictness, definitions)?,
            DefKind::Games => apply_entries::<Game>(file, strictness, definitions)?,
            DefKind::Levels => apply_entries::<Level>(file, strictness, definitions)?,
            DefKind::Attacks => apply_entries::<Attack>(file, strictness, definitions)?,
            DefKind::Weapons => apply_entries::<Weapon>(file, strictness, definitions)?,
            DefKind::Things => apply_entries::<ThingType>(file, strictness, definitions)?,
            DefKind::Lines => apply_entries::<LineType>(file, strictness, definitions)?,
            DefKind::Sectors => apply_entries::<SectorType>(file, strictness, definitions)?,
        }
        Ok(())
    }
}
