use edge_core::domain::{Definitions, RadScriptMap};
use edge_parse::domain::SourceText;

use crate::domain::{RadScriptDefineStore, RadScriptError, RadScriptFile};

pub trait RadScriptService {
    /// Parses all scripts, and returns the ones which are used.
    ///
    /// -AJA- 1999/08/02: New scripts replace old ones.
    ///
    /// Thus triggers in later RTS files/lumps replace those in earlier RTS
    /// files/lumps in the specified level.  Scripts for all levels (`ALL`) are
    /// only removed by `#CLEARALL`.
    ///
    /// Each `WAIT_UNTIL_DEAD` gets its own tag.  [`RadScriptService::parse`] leaves it at 0.
    ///
    /// The `definitions` are those of all DDF files.  Scripts use the names of sounds
    /// and weapons.
    fn load(&self, definitions: &Definitions) -> Result<Vec<RadScriptMap>, RadScriptError>;

    /// Parses one text (`RAD_ParseScript`).  It can use the `defines` of the
    /// files before it, see [`RadScriptFile::defines`].  Unlike the C++ code, this only
    /// returns the result.  It does not change any scripts.
    fn parse(
        &self,
        source: &SourceText,
        defines: &RadScriptDefineStore,
        definitions: &Definitions,
    ) -> Result<RadScriptFile, RadScriptError>;
}
