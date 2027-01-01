use edge_core::domain::Definitions;
use edge_parse::domain::{ParserOptions, SourceText};

use crate::domain::{DefError, DefFile, DefKind};
use crate::port::InboundDefinitionPort;
use crate::service::DefService;
use crate::service::def_parser::DefParser;
use crate::service::entry_target::apply_entries;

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
        let Definitions { sounds, animations, switches, playlist } = definitions;
        match file.kind {
            // A sound names no other sounds.
            DefKind::Sounds => apply_entries(file, strictness, &[], sounds)?,
            DefKind::Animations => apply_entries(file, strictness, sounds, animations)?,
            DefKind::Switches => apply_entries(file, strictness, sounds, switches)?,
            DefKind::Playlists => apply_entries(file, strictness, sounds, playlist)?,
            kind => return Err(DefError::NoModel(kind)),
        }
        Ok(())
    }
}
